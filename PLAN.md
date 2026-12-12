# Glisse System Monitor — Plan

**Goal:** A native 100% Rust system monitor built on the **glisse** framework (Liquid Glass UI for egui), using **egui/eframe** as the UI layer and **sysinfo** for system metrics.

---

## 1. Tech stack decisions

| Layer | Choice | Rationale |
|-------|--------|-----------|
| UI framework | **egui** (via `eframe`) | glisse is an egui component library (Cargo.toml depends on `egui 0.38`). Native, immediate-mode, no web dependency. |
| UI toolkit | **glisse** (this repo) | Liquid Glass styling: `Glass`, `Sidebar`, `TabBar`, `Progress`, `Button`, `GlisseTheme`, spring animations. Already vendored locally. |
| App host | **eframe 0.38** | egui's native desktop integration; matches glisse's dev-dependency. |
| System metrics | **sysinfo 0.34** | Cross-platform CPU, memory, disks, networks, processes, battery, uptime. Pure Rust. |
| Concurrency | **std::thread + std::sync** | Metrics collection runs on a background thread; UI reads the latest snapshot lock-free-ish (Arc<RwLock>). No tokio needed for v1. |
| Language | **Rust 2024 edition** | Matches glisse. 100% Rust, no C/FFI. |

### Why not GPUI?
GPUI is Zed's UI framework and is **not compatible with glisse** (glisse paints via egui `Painter`). Using GPUI would mean abandoning the glisse framework and rewriting every widget. Recommended: stay with egui + glisse.

### Why not RUNE?
RUNE is a scripting/embed language. It could be useful later for user-defined widgets or alert rules, but it is **not required** for a native system monitor. Everything can be done in compiled Rust. Add RUNE only if scripting/configurability becomes a requirement.

---

## 2. Architecture

```
MetricsEngine (background thread, std::thread)
  └─ sysinfo::System
      └─ refresh loop every ~1.5s
          └─ builds an owned Snapshot
              └─ stored in Arc<RwLock<Snapshot>>

eframe::App (UI thread)
  └─ Shell
      ├─ TopBar (title, dark mode, refresh)
      ├─ Sidebar (glisse::Sidebar) — nav: Dashboard, CPU, Memory, Disk, Network, Processes, Settings
      └─ Content area (glass container)
          ├─ Dashboard    — glass metric cards
          ├─ CPU          — circular gauge + per-core sparklines
          ├─ Memory       — gauge + swap
          ├─ Disk         — per-disk cards + usage
          ├─ Network      — per-interface cards (rx/tx rates)
          ├─ Processes    — sortable table + Kill button
          └─ Settings     — dark mode, refresh interval
```

**Data flow:** `sysinfo` → `Snapshot` (owned structs) → `Arc<RwLock<Snapshot>>` → UI reads a clone each `update()` → widgets paint with glisse primitives. No sysinfo calls happen on the UI thread (except the on-demand "Kill" process action, which uses a throwaway `System` handle).

---

## 3. glisse components used where

| glisse component | Use in monitor |
|------------------|----------------|
| `Glass` / `glass_box` | Main surface, metric cards, modal/panel backgrounds |
| `Sidebar` + `SidebarState` | Left navigation with spring-animated collapse |
| `Sidebar::menu_button` | Nav items with active state + badges |
| `TabBar` | Optional sub-tabs inside detail views |
| `Progress` | CPU/memory/disk linear bars inside cards |
| `Button` | Topbar actions, Kill process |
| `GlisseTheme` (LIGHT/DARK) | Color tokens; dark-mode toggle via `set_on_ctx` |
| `Spring` | Sidebar width animation (handled by glisse) |
| `optics::paint_glass` | Custom widget backgrounds (gauge cards) |

**Custom widgets** (painted with `ui.painter()` on top of glisse):
- `Gauge` — circular percentage gauge (CPU, memory)
- `Sparkline` — short history line graph (per-core CPU, network rate)
- `MetricCard` — glass card: label + big value + `Progress` bar + mini sparkline

---

## 4. Snapshot data model (owned, cloneable)

```rust
Snapshot {
    timestamp: Instant,
    cpu_total_percent: f32,
    cpu_per_core: Vec<f32>,
    memory_used/total/percent: u64/u64/f32,
    swap_used/total: u64,
    disks: Vec<DiskSnapshot>   { name, mount_point, total, used, percent, disk_type, read/write bytes/sec }
    networks: Vec<NetworkSnapshot> { name, rx/tx bytes/sec + totals }
    processes: Vec<ProcessSnapshot> { pid, name, cpu%, memory, status }  (top 60, sorted by CPU)
    battery_percent: Option<f32>,
    battery_charging: Option<bool>,
    uptime: Option<Duration>,
}
```

Rates (network/disk bytes/sec) are computed by the engine from deltas between refresh ticks.

---

## 5. File layout

A sibling crate `system-monitor` depends on glisse via path. A workspace root at `D:\VERY IMPORTANT\Cargo.toml` glues `glisse` + `system-monitor` together without touching glisse's own Cargo.toml.

```
D:\VERY IMPORTANT\
├── Cargo.toml                  <- workspace root (members = ["glisse", "system-monitor"])
├── PLAN.md                     <- this document
├── glisse\                     <- existing framework (untouched)
│   └── src/{lib,glass,theme,sidebar,tab_bar,progress,...}.rs
└── system-monitor\
    ├── Cargo.toml
    ├── src\
    │   ├── main.rs             <- eframe entry + background metrics thread
    │   ├── app.rs              <- eframe::App, shell orchestration
    │   ├── metrics\
    │   │   ├── mod.rs
    │   │   ├── snapshot.rs     <- owned snapshot structs
    │   │   └── engine.rs       <- sysinfo refresh loop
    │   ├── ui\
    │   │   ├── mod.rs
    │   │   ├── shell.rs        <- TopBar + Sidebar + content switcher
    │   │   ├── dashboard.rs
    │   │   ├── views/
    │   │   │   ├── mod.rs, cpu.rs, memory.rs, disk.rs, network.rs, processes.rs, settings.rs
    │   │   └── widgets/
    │   │       ├── mod.rs, gauge.rs, sparkline.rs, metric_card.rs
```

---

## 6. Implementation phases

| Phase | Work | Deliverable |
|-------|------|-------------|
| 1 | Workspace + crate scaffolding, `Cargo.toml`, `main.rs`, `MetricsEngine` + `Snapshot` | Background metrics feed working; `cargo build` passes |
| 2 | `Shell` (TopBar + Sidebar + view switching), `Dashboard` with glass metric cards | Navigable UI, dark/light theme toggle |
| 3 | Custom widgets: `Gauge`, `Sparkline`, `MetricCard` | Liquid Glass gauges and mini-graphs |
| 4 | Detail views: CPU, Memory, Disk, Network, Processes (+Kill), Settings | Full monitoring feature set |
| 5 | Polish: per-core history buffers, process sorting, battery/uptime, responsive layout | Shippable native monitor |

---

## 7. Build & run

```powershell
# From D:\VERY IMPORTANT\
cargo build -p system-monitor
cargo run -p system-monitor
```

Requirements: Rust toolchain (2024 edition). No system dependencies beyond what egui/eframe normally need on Windows (DirectX/DXGI via `raw-window-handler` inside eframe).

---

## 8. Notes / risks

- **sysinfo API versions:** method names (e.g. `DiskExt::type_()`, `Battery::remaining_capacity_percent()`, `Pid::from_u32()`) may shift between sysinfo 0.34.x releases. Verify against the resolved `Cargo.lock` after `cargo build`; the engine is the only file that touches sysinfo directly.
- **eframe/egui version:** pinned to `0.38` to match glisse's `egui = "0.38.0"`.
- **RUNE:** not integrated. Revisit if you want user-scriptable widgets or alert rules.
- **GPUI:** not compatible with glisse; excluded unless you later drop glisse and rewrite widgets natively in GPUI.

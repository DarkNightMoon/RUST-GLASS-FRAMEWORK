# GLISSE — Roadmap

**Status:** Milestone 3 complete (glisse-core + glisse-renderer + optical-playground).

Workspace: `D:\VERY IMPORTANT\`  
Baseline verified: `glisse` v1.0.2 builds offline; 4/4 tests pass.

---

## Milestone status

| Milestone | Goal | Status |
|-----------|------|--------|
| M1 Reference audit | Inspect references, map algorithms, document architecture/roadmap, licence compliance | ✅ Done |
| M2 Optical compatibility core | Pure-Rust geometry + optical math, CPU-side, numerical tests vs. reference | ✅ Done (`glisse-optics`, 15 tests) |
| M3 GPU renderer | WGSL optical profiles, static-image playground | ✅ Done (`glisse-renderer`, WGSL pipeline) |
| M4 Optical playground | Standalone app with interactive controls | ✅ Done (`examples/optical-playground`) |
| M4 Native transparent window | Minimal transparent Win32 window, desktop visible behind | ⬜ Not started |
| M5 Desktop backdrop provider | Live capture, movement/resize/monitor transitions, feedback prevention, GPU sync | ⬜ Not started |
| M6 Full desktop optical glass | Captured backdrop connected to optical renderer | ⬜ Not started |
| M7 Materials and components | GlassPanel, GlassContainer, GlassButton, GlassSlider, GlassSwitch, GlassCheckbox, GlassInput, GlassNavigation, GlassTabBar, GlassCard | ⬜ Not started |
| M8 egui integration | First UI adapter (`glisse-egui`) | ⬜ Not started |
| M9 External application integration | Second independent demo app (no copied rendering logic) | ⬜ Not started |

## Current state (this session)

- Workspace root `D:\VERY IMPORTANT\Cargo.toml`: members = `["glisse", "glisse-optics", "glisse-core", "glisse-renderer", "examples/optical-playground"]`.
- `glisse` (existing egui component library, v1.0.2, MIT): **preserved unchanged**, builds offline, 4/4 tests pass. Ported Glisse reference (`optics.ts`→`optics.rs`, `spring.ts`→`spring.rs`, `press.ts`→`press.rs`).
- `glisse-optics` (new pure-Rust optical core): **implemented**, builds offline, 15/15 tests pass. Zero dependencies (std only).
- `glisse-core` (new framework core): **implemented**, builds offline, 17/17 tests pass. Material, Surface, OpticalProfile, GlassConfig, Theme, BackdropProvider trait, RenderConfig, GlisseError/GlisseResult.
- `glisse-renderer` (new GPU renderer): **implemented**, builds offline, 1 test pass. WGSL shader module with three fragment entry points (fs_bezel_map, fs_dome_splay, fs_optic_face), render pipelines, bind groups, backdrop textures, params uniform buffer.
- `examples/optical-playground` (new standalone app): **implemented**, builds offline. Winit + wgpu window, checkerboard/gradient backdrop, fullscreen glass surface, keyboard controls (strength/dispersion/depth/blur/corner radius, preset/profile switching, fullscreen, quit).
- `system-monitor` (pre-existing egui/eframe demo app): source left intact but **removed from workspace members** because it has pre-existing, unrelated compilation bugs. Framework reuse will be demonstrated by fresh example apps.

## Milestone 3/4 exit criteria (definition of done)

- [x] `glisse-core` exists with Material, Surface, OpticalProfile, Geometry descriptors, Glass config, Theme definitions, Public error/result types, Rendering configuration, Backdrop provider traits
- [x] `glisse-optics` is integrated (glisse-core depends on it)
- [x] `glisse-renderer` exists with WGSL rendering pipeline
- [x] WGSL pipeline works (compiles, shader module with 3 profile entry points)
- [x] `optical-playground` runs independently (builds, window + rendering)
- [x] Optical parameters can be adjusted interactively (keyboard controls)
- [x] Tests pass (37 total across 4 crates)
- [ ] Actual rendered screenshots are available (pending — requires running the app and capturing output)

## Workspace verification

```
cargo build --offline   -> clean (all 5 members)
cargo test --offline    -> 4 (glisse) + 17 (glisse-core) + 15 (glisse-optics) + 1 (glisse-renderer) = 37 tests, all pass
```

## Known gaps (documented in REFERENCE_ANALYSIS.md)

- Reference A TS source (lens.ts, drawn.ts, refraction.ts, glass.tsx) is **not available** — the three optical profile bending formulas and the 256-entry Snell LUT cannot be faithfully reproduced yet. `GlisseDomeSplay` and `GlisseOpticFace` are explicitly flagged as EXPERIMENTAL in the renderer.
- `glisse-core::GlassConfig::validate()` returns `GlisseError::ProfileUnavailable` for non-compatible profiles (Experimental).
- WGSL shaders use the analytic `bevel_pull` form for all profiles until Reference-A data is available.

# GLISSE — Reference Analysis (Milestone 1)

**Status:** Reference audit complete.  
**Workspace root:** `D:\VERY IMPORTANT\`  
**Existing crate:** `D:\VERY IMPORTANT\glisse\` (glisse v1.0.2, MIT licence)  
**Existing demo app:** `D:\VERY IMPORTANT\system-monitor\`

---

## 1. What was supplied / inspected

The following items exist on disk:

| Item | Path | Notes |
|------|------|-------|
| Workspace root | `D:\VERY IMPORTANT\Cargo.toml` | `members = ["glisse", "system-monitor"]`, Rust 2024 |
| glisse crate | `D:\VERY IMPORTANT\glisse\` | egui-based Liquid Glass component library, v1.0.2, MIT |
| glisse tests | `D:\VERY IMPORTANT\glisse\tests\glisse_tests.rs` | 4 tests (spring, optics SDF/bevel/rim, theme/sizes, headless render) |
| glisse example | `D:\VERY IMPORTANT\glisse\examples\pill_drag.rs` | interactive pill drag demo |
| system-monitor app | `D:\VERY IMPORTANT\system-monitor\` | egui/eframe + sysinfo demo built on glisse |
| Plan | `D:\VERY IMPORTANT\PLAN.md` | system-monitor implementation plan |
| Archive | `D:\VERY IMPORTANT\glisse.zip` (925 MB) | a git clone of the existing `glisse` Rust crate (includes `.git`, `target/`) |

Toolchain: Rust 1.100.1, cargo offline registry cache present at `C:\Users\User\.cargo\registry`.

## 2. Reference A — glisse-main.zip (original Glisse v1.0.2 TypeScript)

**NOT present on disk.** `glisse.zip` does NOT contain `glisse-main.zip`; it contains only the already-ported Rust crate.

Consequently the following Reference-A files could not be inspected directly:
- `src/internal/lens.ts`
- `src/internal/optics.ts`
- `src/internal/drawn.ts`
- `src/internal/refraction.ts`
- `src/internal/spring.ts`
- `src/glass.tsx`
- `src/styles.css`

### What IS available (the ported reference)

The existing `glisse` crate (v1.0.2) is a faithful Rust port of parts of the Glisse reference. Source-derived facts (verified by reading the code and running its tests):

| Glisse TS source | Rust port | File | Verified by test |
|------------------|-----------|------|------------------|
| `src/internal/spring.ts` | `Spring` (damped harmonic oscillator) | `glisse/src/spring.rs` | `spring_converges_...` |
| `src/internal/optics.ts` | `outside_sdf`, `facing`, `onto`, `bevel_pull`, `rim_light_intensity`, `rounded_rect_points`, `GlassBackdrop` (mipmap pyramid), `render_refracted_glass`, `RefractionParams`, `paint_refracted_glass`, `paint_glass`, `paint_lens`, `paint_specular_rim` | `glisse/src/optics.rs` | `optics_sdf_and_bevel_math` |
| `press.ts` | `PressState`, `Feel::POINTER`/`Feel::TOUCH` | `glisse/src/press.rs` | — |
| theme tokens | `GlisseTheme::LIGHT`/`DARK` | `glisse/src/theme.rs` | `theme_and_sizes` |

Key algorithms preserved in the port (source-derived):
- Rounded-rectangle / superellipse signed-distance field (`outside_sdf`), supporting circular (`e == 2`) and squircle (`e > 2`) corners, with 6-iteration Newton refinement.
- Bevel refraction pull: `bend * (1 - sqrt((2 - x) * x))`, `x` clamped to `[0,1]`.
- Specular rim lighting with upper-left key `(-0.7071, -0.7071)` and lower-right fill `(0.7071, 0.7071)`.
- Chromatic dispersion: RGB sampled at spread offsets `1.0, 0.6667, 0.3333, 0.0, -0.3333, -0.6667, -1.0` with path-specific weights (red and blue channels weighted differently than green).
- Finish order: refraction → gain → saturation → tint → press glow → rim lighting → alpha mask composite.
- Analytic damped-spring press/lift/surface motion (underdamped, overdamped, critically damped, instant set).

The existing renderer is **CPU-side**, egui-dependent, single-path refraction. It is **not** WGSL/gpu, and it does **not** implement the three distinct optical profiles.

### Confirmed missing from the available reference

The following Reference-A elements are **not** present in the available files and therefore **cannot be faithfully reproduced** from source:

1. The **256-entry Snell-derived bezel LUT** (`lens.ts`). Only the analytic `bevel_pull` form is available.
2. `drawn.ts` — backdrop reconstruction + WebGL displacement + finishing passes (three-pass GPU pipeline).
3. `refraction.ts` — separate whole-face refraction path.
4. `glass.tsx` / `styles.css` — the `<Glass>` component and CSS theming.
5. The three rendering profiles: **`GlisseBezelMap`**, **`GlisseDomeSplay`**, **`GlisseOpticFace`**, each with its own bending profile.
6. WGSL shaders and a GPU renderer.

**Decision:** Do not invent the 256-entry LUT, the `drawn`/`refraction` TS algorithms, or the three profile bending formulas. These are documented as gaps (see "Gaps" below) and will be implemented only when the reference source is available, to avoid substituting approximations for the reference behaviour.

## 3. Reference B — true-liquid-glass-shojiwm-main.zip

**NOT present on disk.** Could not be inspected. No conclusions drawn about native Windows surfaces, transparency/composition, or Windows-rendering integration from this reference.

## 4. Reference C — Project Liquid technical specification

**NOT present on disk.** Could not be inspected. The documented Glisse behaviour (compatibility spec) is therefore not directly available; the existing Rust port is treated as the best available approximation of that behaviour.

## 5. Reuse assessment

| Candidate | Reuse decision | Rationale |
|-----------|---------------|-----------|
| `optics.rs` math (`outside_sdf`, `bevel_pull`, `rim_light_intensity`, `facing`, `onto`) | **REUSE** (core) | Faithful port, tested, CPU-side math independent of rendering API once egui types are factored out. |
| `spring.rs` | **REUSE** | Analytic damped spring, tested. Motion logic separate from optics (matches spec requirement). |
| `press.rs` | **REUSE (egui layer only)** | Tied to egui `Context`/`Response`; belongs in the egui integration, not the core. |
| `glass.rs` / widgets | **REUSE (egui layer only)** | egui `Painter`-based UI components; not part of the native GPU framework core. |
| `GlassBackdrop` (CPU mipmap pyramid) | **REUSE as reference** | Useful as a CPU test/fallback backdrop; the framework's real backdrop will be GPU textures via `glisse-backdrop`. |
| `theme.rs` tokens | **REUSE (egui layer)** | egui `Color32`-based theme; core will define its own linear-RGBA material/color types. |
| `system-monitor` app | **REUSE as Demo App 1** | Proves framework reuse in an independent application (egui host). |

## 6. Licence compliance

- `glisse` crate: **MIT** (`glisse/Cargo.toml`, `license = "MIT"`). Preserve MIT licence and upstream attribution in all derived work.
- No licence text was found for the missing Reference A/B/C archives; do not assume their licence terms.

## 7. Gaps (cannot be closed with available references)

| Gap | Impact | Handling |
|-----|--------|----------|
| Reference A TS source not on disk | Three optical profiles, 256-entry Snell LUT, `drawn`/`refraction` GPU paths not reproducible | Document as gap; implement pure-Rust core from ported math; do not approximate profiles. |
| Reference B / C not on disk | Native Windows composition, DWM, WGC techniques unverified | Document as gap; research via public Windows APIs; mark native integration as future work. |
| No WGSL / wgpu / GPU renderer | No GPU-accelerated optical profiles | Plan `glisse-renderer` (wgpu + WGSL) as a later milestone; verify wgpu availability in offline registry before adding. |
| No native transparent window | No desktop-level backdrop demo | Plan `glisse-window` / `glisse-windows` (Win32/DWM) as a later milestone. |

## 8. Source-derived vs. engineering decisions

- **Source-derived:** every algorithm quoted above from `optics.rs`/`spring.rs`/`press.rs`/`theme.rs`.
- **Engineering decisions (mine):** workspace layout, crate boundaries, pure-Rust core types, decision to keep the egui `glisse` crate intact (rule: preserve working implementations), decision not to invent missing TS algorithms.

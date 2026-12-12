# GLISSE — Architecture (Milestone 3/4 complete)

**Status:** Implemented through M4 (glisse-core, glisse-renderer, optical-playground).  
**Workspace root:** `D:\VERY IMPORTANT\`  
**Licence:** MIT (matching the existing `glisse` crate).

---

## 1. Design goals

- **Reusable framework, not a one-off app.** The same material/surface descriptors work in multiple applications (optical-playground is Demo App 1; a second standalone app is planned for M9).
- **Optical fidelity is non-negotiable.** Preserve the ported Glisse algorithms (refraction, bezel pull, SDF corners, rim lighting, chromatic dispersion weights, damped-spring motion). Do not replace refraction with generic blur; do not equate transparency/Mica/Acrylic with Liquid Glass.
- **Core independent of UI frameworks and Windows APIs.** `glisse-core`/`glisse-optics` are pure Rust; Windows-specific code lives behind narrow, documented interfaces (future `glisse-windows`/`glisse-backdrop`).
- **Layered.** Core → Optics → Materials → Renderer → Backdrop → Window → egui integration → Applications.

## 2. Workspace layout

```
D:\VERY IMPORTANT\                    <- workspace root (Cargo.toml)
├── ARCHITECTURE.md
├── REFERENCE_ANALYSIS.md
├── ROADMAP.md
├── LICENSE                           <- MIT (reuse existing glisse licence text)
├── Cargo.toml                        <- workspace root: members below
│
├── glisse\                           <- existing egui UI component library (v1.0.2, PRESERVED)
│   └── src/{lib,glass,optics,spring,press,theme, ...widgets}.rs
├── glisse-core\                      <- framework core (Material, Surface, Profile, ...)
│   └── src/{lib,error,material,profile,renderer,surface,theme,backdrop}.rs
├── glisse-optics\                    <- pure-Rust optical math (SDF, bezel, refraction, lighting)
│   └── src/{lib,geometry,bezel,lighting,refraction}.rs
├── glisse-renderer\                  <- WGSL GPU optical renderer
│   └── src/{lib,context,pipeline,renderer,shaders,textures}.rs
├── examples\optical-playground\      <- standalone visual testing app
│   └── src/main.rs
├── system-monitor\                   <- Demo app source (removed from workspace; pre-existing bugs)
│   └── src/{main,app,metrics,ui}
│
└── assets\                           <- (planned) reference archives, test backdrops
```

## 3. Crate responsibilities

**glisse-core** (pure Rust, depends only on `glisse-optics`)
- `Material` — optical parameters (strength, dispersion, depth, max_depth, bezel, blur, saturation, gain, tint, rim lighting)
- `Surface` — geometry descriptor (size, corner radius, corner shape, transform, tint, opacity)
- `OpticalProfile` enum — `GlisseBezelMap`, `GlisseDomeSplay`, `GlisseOpticFace`, `Experimental`
- `GlassConfig` — combined material + surface + profile configuration with validation
- `Theme` / `LinearRgba` — linear RGBA color tokens (light/dark presets)
- `BackdropProvider` trait — abstraction for acquiring backdrop textures
- `RenderConfig` / `FrameStats` — rendering pipeline configuration and statistics
- `GlisseError` / `GlisseResult` — public error and result types

**glisse-optics** (pure Rust, std only, dependency-free)
- Rounded-rectangle / superellipse SDF, surface normals, edge-distance, AA masks
- Bezel refraction (`bevel_pull` analytic form; `BezelLut` container reserved for Reference A 256-entry Snell data)
- Rim lighting (key/fill)
- Refraction core parameterized over `BackdropSampler` trait (CPU-testable, GPU-compatible)
- Dispersion-weighted RGB sampling (offsets 1.0/0.6667/0.3333/0/-0.3333/-0.6667/-1.0)
- Gain/saturation/tint/press-glow/rim/coverage finishing

**glisse-renderer** (depends on `glisse-core`, `glisse-optics`, `wgpu`, `bytemuck`)
- `RenderContext` — wgpu device/queue/adapter management
- `OpticalPipeline` — one `wgpu::RenderPipeline` per optical profile, shared bind group layout
- `GlisseRenderer` — main renderer: uploads params uniform, creates bind groups, issues draw calls
- `BackdropTexture` — GPU texture with mipmaps for frost/blur LOD sampling
- WGSL shaders with three fragment entry points (`fs_bezel_map`, `fs_dome_splay`, `fs_optic_face`)
- Flat f32 uniform array layout (avoids std140 alignment issues)

**glisse** (existing egui component library, v1.0.2, PRESERVED)
- egui `Painter`-based UI components (Glass, Button, Switch, Slider, etc.)
- CPU-side `render_refracted_glass` and `paint_glass`
- Analytic damped spring (`spring.rs`) and press/stretch (`press.rs`)

**examples/optical-playground** (standalone app, depends on all framework crates)
- Winit + wgpu window, checkerboard/gradient backdrop
- Fullscreen glass surface rendered via `glisse-renderer`
- Keyboard controls: strength/dispersion/depth/blur/corner radius, preset/profile switching, fullscreen, quit

## 4. Layering & dependency direction

```
app (optical-playground / future system-monitor / future desktop-glass)
    ^
glisse-egui (future egui adapter — not yet created)
    ^
glisse-window  glisse-backdrop  glisse-materials (future)
    ^             |               |
glisse-windows  |               |
    ^           |               |
glisse-renderer (wgpu/WGSL)     |
    ^                           |
glisse-optics (pure Rust) <-----+
    ^
glisse-core (pure Rust, depends on glisse-optics)
```

Core and optics know nothing of wgpu, egui, Win32, or DWM.

## 5. Backdrop vs. underlay distinction

The framework distinguishes **capturing a desktop image** (a GPU texture of desktop content) from **obtaining a valid underlay for a transparent native window** (what the DWM composites behind the HWND). The `BackdropProvider` trait abstracts this; capture feedback loops, self-capture prevention, and GPU synchronization are handled in the provider/window layer, never in the optical renderer.

## 6. Native window requirements (deferred to `glisse-windows`/`glisse-window`)

Transparent native rectangular window, resizable, dragging, minimize/maximize/restore, correct alpha compositing, rounded surfaces where supported, transparent regions, interactive controls, correct input routing, high-DPI. DWM / Windows Composition investigated; Mica/Acrylic offered only as optional fallback, never as Glisse refraction.

## 7. Documented architectural compromises

1. **Existing `glisse` egui crate preserved as-is.** It is egui-dependent and CPU-based; it is the egui UI/demo layer, not the native GPU core.
2. **Three optical profiles not yet faithfully reproducible.** The 256-entry Snell LUT and `drawn`/`refraction` TS paths are unavailable (Reference A not on disk). `glisse-renderer` ships all three profile entry points, but `GlisseDomeSplay` and `GlisseOpticFace` are explicitly flagged EXPERIMENTAL (use `bevel_pull` as placeholder). `GlassConfig::validate()` returns `GlisseError::ProfileUnavailable` for non-compatible profiles.
3. **`glisse-core` depends on `glisse-optics`** for low-level math. Core defines data types; optics defines algorithms.
4. **No egui dependency in core or renderer.** egui is only used by the existing `glisse` crate and (optionally) future example apps.
5. **Flat f32 uniform array** used in WGSL shaders to avoid std140 alignment complexity.

## 8. Open questions / risks

- Reference A source (lens.ts/drawn.ts/refraction.ts) not available — three profile bending formulas and 256-entry Snell LUT cannot be verified.
- Desktop capture (Windows Graphics Capture / DXGI Desktop Duplication) not yet implemented.
- Self-capture prevention for transparent full-backdrop windows must be tested empirically.
- winit 0.30 / wgpu 30.x API deprecation warnings in playground (cosmetic only).

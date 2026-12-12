use egui::{Color32, Context, Id, Painter, Pos2, Rect, Ui, Vec2};
use glisse::{
    optics::{paint_refracted_glass, GlassBackdrop, RefractionParams},
    theme::{CornerShape, GlassVariant, GlisseTheme},
    GlassStyle,
};

/// Manages a CPU-side `GlassBackdrop` representing the window background
/// that Liquid Glass surfaces refract through.
///
/// egui's immediate mode cannot automatically capture the framebuffer behind
/// each widget, so we build a backdrop texture manually. It is painted once
/// per frame and reused by all glass surfaces so they refract a consistent
/// underlying scene.
pub struct OpticalGlassBackdrop {
    backdrop: GlassBackdrop,
    screen_size: Vec2,
    bg_color: Color32,
    needs_rebuild: bool,
}

impl OpticalGlassBackdrop {
    pub fn new(size: Vec2, bg_color: Color32) -> Self {
        let w = size.x.max(1.0) as usize;
        let h = size.y.max(1.0) as usize;
        let mut backdrop = GlassBackdrop::new(w, h, bg_color);
        backdrop.rebuild_mips();
        Self {
            backdrop,
            screen_size: size,
            bg_color,
            needs_rebuild: false,
        }
    }

    pub fn update(&mut self, size: Vec2, bg_color: Color32) {
        if (size - self.screen_size).length() > 0.5 || bg_color != self.bg_color {
            self.screen_size = size;
            self.bg_color = bg_color;
            self.needs_rebuild = true;
        }
    }

    pub fn ensure_built(&mut self) {
        if self.needs_rebuild {
            let w = self.screen_size.x.max(1.0) as usize;
            let h = self.screen_size.y.max(1.0) as usize;
            self.backdrop = GlassBackdrop::new(w, h, self.bg_color);
            // Add a subtle pattern so refraction & displacement are visible.
            // A flat color would refract invisibly.
            let lum = self.bg_color.r() as f32 * 0.299
                + self.bg_color.g() as f32 * 0.587
                + self.bg_color.b() as f32 * 0.114;
            let grid_color = if lum > 127.5 {
                Color32::from_rgba_unmultiplied(0, 0, 0, 15)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 20)
            };
            self.backdrop.draw_grid(40.0, grid_color);
            // Soft radial vignette so edges refract differently from center
            let cx = w as f32 * 0.5;
            let cy = h as f32 * 0.5;
            let vignette = Color32::from_rgba_unmultiplied(0, 0, 0, 30);
            self.backdrop.fill_circle(
                Pos2::new(cx, cy),
                (w.min(h) as f32) * 0.55,
                vignette,
            );
            self.backdrop.rebuild_mips();
            self.needs_rebuild = false;
        }
    }

    pub fn backdrop(&self) -> &GlassBackdrop {
        &self.backdrop
    }

    pub fn screen_size(&self) -> Vec2 {
        self.screen_size
    }

    pub fn bg_color(&self) -> Color32 {
        self.bg_color
    }
}

/// Shared backdrop state so it can be accessed from multiple paint calls within a frame.
pub struct SharedBackdrop(pub Option<OpticalGlassBackdrop>);

impl SharedBackdrop {
    pub fn new() -> Self {
        Self(None)
    }

    pub fn get_or_create(&mut self, size: Vec2, bg_color: Color32) -> &mut OpticalGlassBackdrop {
        if self.0.is_none() {
            let mut b = OpticalGlassBackdrop::new(size, bg_color);
            b.ensure_built();
            self.0 = Some(b);
        }
        let b = self.0.as_mut().unwrap();
        b.update(size, bg_color);
        b.ensure_built();
        b
    }
}

/// Paint true optical Liquid Glass using `paint_refracted_glass()`.
/// This provides genuine refraction, displacement, chromatic dispersion,
/// and specular rim lighting — unlike `glass_box()`/`paint_glass()` which
/// only paints a translucent fill + rim.
pub fn paint_optical_glass(
    ctx: &Context,
    painter: &Painter,
    id: Id,
    backdrop: &GlassBackdrop,
    backdrop_origin: Pos2,
    rect: Rect,
    radius: f32,
    theme: &GlisseTheme,
    interactive: bool,
) {
    if !rect.is_positive() {
        return;
    }
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);

    // Read hover/press state for interactive surfaces
    let resp = ctx.read_response(id);
    let (hovered, pressed, focused) = if let Some(r) = resp {
        (
            r.hovered(),
            r.is_pointer_button_down_on(),
            r.has_focus(),
        )
    } else {
        (false, false, false)
    };

    let style = GlassStyle {
        variant: GlassVariant::Regular,
        corner_shape: CornerShape::Round,
        tint: if theme.dark {
            Some(Color32::from_rgba_premultiplied(20, 20, 22, 150))
        } else {
            Some(Color32::from_rgba_premultiplied(245, 246, 248, 160))
        },
        active: pressed,
        hovered,
        pressed,
        focused,
        pointer_uv: Vec2::splat(0.5),
        rim_shine: Some(theme.rim_shine),
        shadow_scale: 1.0,
        ..Default::default()
    };

    paint_refracted_glass(ctx, painter, id, backdrop, backdrop_origin, rect, r, theme, style);
}

/// Paint optical glass using the widget's layout rect (like `glass_box()`).
/// Call this instead of `Glass::show()` for true optical refraction.
pub fn paint_optical_glass_box(
    ctx: &Context,
    ui: &mut Ui,
    id_source: impl std::hash::Hash + std::fmt::Debug,
    backdrop: &OpticalGlassBackdrop,
    backdrop_origin: Pos2,
    glass: &glisse::Glass,
    add_contents: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(id_source);
    let rect = ui.available_rect_before_wrap();
    let theme = glisse::GlisseTheme::from_ctx(ui.ctx());

    // Paint refracted glass first (behind contents)
    paint_optical_glass(
        ctx,
        ui.painter(),
        id,
        backdrop.backdrop(),
        backdrop_origin,
        rect,
        glass.corner_radius,
        &theme,
        glass.interactive,
    );

    // Paint contents inside the glass surface
    let frame_resp = egui::Frame::NONE.inner_margin(glass.padding).show(ui, add_contents);

    // Interaction layer on top
    let sense = if glass.interactive {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::hover()
    };
    ui.interact(rect, id, sense);
    let _ = frame_resp;
}

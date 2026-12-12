use egui::{AsIdSalt, Color32, InnerResponse, Rect, Sense, Ui};

use crate::{
    optics::{paint_glass, GlassStyle},
    press::{Feel, PressState},
    theme::{CornerShape, GlassVariant, GlisseTheme},
};

/// A Liquid Glass container surface, analogous to SwiftUI's `glassEffect` and Glisse's `<Glass>`.
pub struct Glass {
    pub variant: GlassVariant,
    pub interactive: bool,
    pub tint: Option<Color32>,
    pub corner_radius: f32,
    pub corner_shape: CornerShape,
    pub padding: egui::Margin,
}

impl Default for Glass {
    fn default() -> Self {
        Self {
            variant: GlassVariant::Regular,
            interactive: false,
            tint: None,
            corner_radius: 16.0,
            corner_shape: CornerShape::Round,
            padding: egui::Margin::same(12),
        }
    }
}

impl Glass {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: GlassVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn corner_shape(mut self, shape: CornerShape) -> Self {
        self.corner_shape = shape;
        self
    }

    pub fn padding(mut self, padding: impl Into<egui::Margin>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let id = ui.next_auto_id();
        glass_box(ui, id, &self, add_contents)
    }
}

/// Convenience helper for `Glass::show` that paints the glass surface behind `add_contents`
/// using the measured layout rect (with 1-frame warm-up on initial mount).
pub fn glass_box<R>(
    ui: &mut Ui,
    id_source: impl AsIdSalt,
    glass: &Glass,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let theme = GlisseTheme::from_ctx(ui.ctx());
    let id = ui.make_persistent_id(id_source);
    let prev_id = id.with("prev_rect");
    let press_id = id.with("press");

    let prev_rect = ui.ctx().data(|d| d.get_temp::<Rect>(prev_id));
    if let Some(rect) = prev_rect {
        let resp = ui.ctx().read_response(id);
        let (hovered, pressed, focused, drawn_rect, pointer_uv) = if let Some(r) = resp {
            let xform = if glass.interactive {
                PressState::update(ui.ctx(), press_id, &r, true, true, Feel::POINTER)
            } else {
                Default::default()
            };
            (
                glass.interactive && r.hovered(),
                glass.interactive && r.is_pointer_button_down_on(),
                glass.interactive && r.has_focus(),
                xform.apply(rect),
                xform.pointer_uv,
            )
        } else {
            (false, false, false, rect, egui::Vec2::splat(0.5))
        };

        paint_glass(
            ui.painter(),
            drawn_rect,
            glass.corner_radius,
            &theme,
            GlassStyle {
                variant: glass.variant,
                corner_shape: glass.corner_shape,
                tint: glass.tint,
                hovered,
                pressed,
                focused,
                pointer_uv,
                ..Default::default()
            },
        );
    } else {
        ui.ctx().request_repaint();
    }

    let frame_resp = egui::Frame::NONE.inner_margin(glass.padding).show(ui, add_contents);
    let rect = frame_resp.response.rect;
    ui.ctx().data_mut(|d| d.insert_temp(prev_id, rect));

    let sense = if glass.interactive { Sense::click_and_drag() } else { Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    InnerResponse::new(frame_resp.inner, resp)
}

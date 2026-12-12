use egui::{CornerRadius, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::{
    optics::paint_lens,
    spring::Spring,
    theme::{with_alpha_mul, GlisseTheme},
};

#[derive(Debug, Clone)]
struct SliderState {
    lift: Spring,
}

impl Default for SliderState {
    fn default() -> Self {
        Self {
            lift: Spring::new(0.0, 2000.0, 80.0),
        }
    }
}

/// Liquid Glass slider with a spring-lifted lens thumb matching `glisse/src/slider.tsx`.
pub struct Slider<'a> {
    pub value: &'a mut f32,
    pub min: f32,
    pub max: f32,
    pub step: Option<f32>,
    pub width: f32,
    pub disabled: bool,
}

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f32, min: f32, max: f32) -> Self {
        Self {
            value,
            min,
            max,
            step: None,
            width: 220.0,
            disabled: false,
        }
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let width = self.width.min(ui.available_width()).max(60.0);
        let height = 28.0;
        let sense = if self.disabled {
            Sense::hover()
        } else {
            Sense::click_and_drag()
        };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        let id = response.id;

        let mut state = ui.ctx().data(|d| d.get_temp::<SliderState>(id).unwrap_or_default());

        let thumb_rest_w = 24.0;
        let track_left = rect.left() + thumb_rest_w * 0.5;
        let track_right = rect.right() - thumb_rest_w * 0.5;
        let track_span = (track_right - track_left).max(1.0);
        let range = (self.max - self.min).max(1e-6);

        if !self.disabled {
            let active = response.is_pointer_button_down_on();
            state.lift.set(if active { 1.0 } else { 0.0 }, false, None);

            if active || response.clicked() {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                    let frac = ((pos.x - track_left) / track_span).clamp(0.0, 1.0);
                    let mut next = self.min + frac * range;
                    if let Some(step) = self.step {
                        if step > 0.0 {
                            next = ((next - self.min) / step).round() * step + self.min;
                        }
                    }
                    next = next.clamp(self.min, self.max);
                    if (next - *self.value).abs() > 1e-6 {
                        *self.value = next;
                        response.mark_changed();
                    }
                }
            }
        } else {
            state.lift.set(0.0, true, None);
        }

        let lift_v = state.lift.tick(ui.ctx()).clamp(0.0, 1.0);
        ui.ctx().data_mut(|d| d.insert_temp(id, state));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let alpha = if self.disabled { 0.45 } else { 1.0 };
            let frac = ((*self.value - self.min) / range).clamp(0.0, 1.0);
            let thumb_x = track_left + frac * track_span;
            let cy = rect.center().y;

            let track_h = 6.0;
            let track_rect = Rect::from_min_max(
                egui::pos2(rect.left(), cy - track_h * 0.5),
                egui::pos2(rect.right(), cy + track_h * 0.5),
            );
            painter.rect_filled(track_rect, CornerRadius::same(3), with_alpha_mul(theme.rail, alpha));

            let fill_rect = Rect::from_min_max(
                egui::pos2(rect.left(), cy - track_h * 0.5),
                egui::pos2(thumb_x.max(rect.left() + 6.0), cy + track_h * 0.5),
            );
            painter.rect_filled(fill_rect, CornerRadius::same(3), with_alpha_mul(theme.fill, alpha));

            // Lifted thumb swells from 0.6x to 1.0x (matching slider.tsx `0.6 + 0.4 * amount`)
            let scale = 0.6 + 0.4 * lift_v;
            let thumb_w = 38.0 * scale;
            let thumb_h = 26.0 * scale;
            let thumb_rect = Rect::from_center_size(egui::pos2(thumb_x, cy), Vec2::new(thumb_w, thumb_h));

            // Magnified track glimpse inside the lifted lens
            if lift_v > 0.05 {
                let mag_h = track_h * (1.0 + 0.35 * lift_v);
                let mag_rect = Rect::from_min_max(
                    egui::pos2(thumb_rect.left() + 2.0, cy - mag_h * 0.5),
                    egui::pos2(thumb_rect.right() - 2.0, cy + mag_h * 0.5),
                );
                painter.rect_filled(mag_rect, CornerRadius::same(4), with_alpha_mul(theme.fill, 0.35 * lift_v));
            }

            paint_lens(painter, thumb_rect, thumb_h * 0.5, &theme, lift_v, None);

            if response.has_focus() {
                painter.rect_stroke(
                    thumb_rect.expand(2.5),
                    CornerRadius::same((thumb_h * 0.5 + 2.5).round() as u8),
                    Stroke::new(2.0, theme.ring),
                    egui::StrokeKind::Outside,
                );
            }
        }

        response
    }
}

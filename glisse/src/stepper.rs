use egui::{Pos2, Response, Sense, Stroke, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    press::{Feel, PressState},
    theme::{with_alpha_mul, GlisseTheme, Size},
};

#[derive(Debug, Clone, Default)]
struct StepperState {
    hold_dir: i8,
    hold_start: f64,
    last_repeat: f64,
}

/// Two buttons on one piece of glass that take a number down or up a step,
/// matching `glisse/src/stepper.tsx` (with 450ms hold delay, 100ms repeat interval).
pub struct Stepper<'a> {
    pub value: &'a mut f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub size: Size,
    pub disabled: bool,
}

impl<'a> Stepper<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self {
            value,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            size: Size::Md,
            disabled: false,
        }
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn apply_step(&mut self, dir: i8) -> bool {
        let raw = *self.value + (dir as f64) * self.step;
        let clamped = raw.clamp(self.min, self.max);
        // Round to avoid floating point drift (matching `toFixed(places)` in stepper.tsx)
        let rounded = (clamped * 1e6).round() / 1e6;
        if (rounded - *self.value).abs() > 1e-9 {
            *self.value = rounded;
            true
        } else {
            false
        }
    }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let height = self.size.height();
        let width = height * 2.4;
        let sense = if self.disabled { Sense::hover() } else { Sense::click_and_drag() };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        let id = response.id;

        let xform = PressState::update(ui.ctx(), id.with("press"), &response, !self.disabled, false, Feel::POINTER);
        let drawn_rect = xform.apply(rect);
        let mid_x = drawn_rect.center().x;

        let can_dec = !self.disabled && *self.value > self.min;
        let can_inc = !self.disabled && *self.value < self.max;

        let mut state = ui.ctx().data(|d| d.get_temp::<StepperState>(id).unwrap_or_default());
        let now = ui.ctx().input(|i| i.time);

        if !self.disabled && response.is_pointer_button_down_on() {
            if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                let dir = if pos.x < mid_x { -1 } else { 1 };
                let allowed = if dir < 0 { can_dec } else { can_inc };
                if allowed {
                    if state.hold_dir != dir {
                        state.hold_dir = dir;
                        state.hold_start = now;
                        state.last_repeat = now;
                        if self.apply_step(dir) {
                            response.mark_changed();
                        }
                    } else if now - state.hold_start >= 0.45 && now - state.last_repeat >= 0.10 {
                        state.last_repeat = now;
                        if self.apply_step(dir) {
                            response.mark_changed();
                        }
                    }
                    ui.ctx().request_repaint();
                }
            }
        } else {
            state.hold_dir = 0;
        }
        ui.ctx().data_mut(|d| d.insert_temp(id, state));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let alpha = if self.disabled { 0.45 } else { 1.0 };
            let radius = drawn_rect.height() * 0.5;

            paint_glass(
                painter,
                drawn_rect,
                radius,
                &theme,
                GlassStyle {
                    hovered: !self.disabled && response.hovered(),
                    pressed: xform.pressed,
                    focused: response.has_focus(),
                    pointer_uv: xform.pointer_uv,
                    shadow_scale: alpha,
                    ..Default::default()
                },
            );

            // Center divider
            let div_top = drawn_rect.top() + 6.0;
            let div_bot = drawn_rect.bottom() - 6.0;
            painter.line_segment(
                [Pos2::new(mid_x, div_top), Pos2::new(mid_x, div_bot)],
                Stroke::new(1.0, with_alpha_mul(theme.separator, alpha)),
            );

            // Minus glyph
            let minus_center = Pos2::new((drawn_rect.left() + mid_x) * 0.5, drawn_rect.center().y);
            let minus_col = with_alpha_mul(theme.foreground, if can_dec { alpha } else { 0.35 * alpha });
            painter.line_segment(
                [minus_center - Vec2::new(4.5, 0.0), minus_center + Vec2::new(4.5, 0.0)],
                Stroke::new(1.6, minus_col),
            );

            // Plus glyph
            let plus_center = Pos2::new((mid_x + drawn_rect.right()) * 0.5, drawn_rect.center().y);
            let plus_col = with_alpha_mul(theme.foreground, if can_inc { alpha } else { 0.35 * alpha });
            painter.line_segment(
                [plus_center - Vec2::new(4.5, 0.0), plus_center + Vec2::new(4.5, 0.0)],
                Stroke::new(1.6, plus_col),
            );
            painter.line_segment(
                [plus_center - Vec2::new(0.0, 4.5), plus_center + Vec2::new(0.0, 4.5)],
                Stroke::new(1.6, plus_col),
            );
        }

        response
    }
}

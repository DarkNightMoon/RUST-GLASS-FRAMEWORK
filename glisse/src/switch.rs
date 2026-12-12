use egui::{CornerRadius, Rect, Response, Sense, Ui, Vec2};

use crate::{
    optics::paint_lens,
    spring::Spring,
    theme::{lerp_color, with_alpha_mul, GlisseTheme},
};

/// Exact travel from `glisse/src/switch.tsx`: `57.9 * (26 / 67)`.
const TRAVEL: f32 = 57.9 * (26.0 / 67.0);

#[derive(Debug, Clone)]
struct SwitchState {
    position: Spring,
    color: Spring,
    lift: Spring,
    drag_from: Option<f32>,
    drag_moved: bool,
    drag_start_x: f32,
}

impl SwitchState {
    fn new(checked: bool) -> Self {
        let initial = if checked { 1.0 } else { 0.0 };
        Self {
            position: Spring::new(initial, 1000.0, 80.0),
            color: Spring::new(initial, 1000.0, 80.0),
            lift: Spring::new(0.0, 2000.0, 80.0),
            drag_from: None,
            drag_moved: false,
            drag_start_x: 0.0,
        }
    }
}

/// iOS 26 / macOS Liquid Glass switch matching `glisse/src/switch.tsx`.
pub struct Switch<'a> {
    pub checked: &'a mut bool,
    pub disabled: bool,
}

impl<'a> Switch<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let width = 52.0;
        let height = 26.0;
        let sense = if self.disabled {
            Sense::hover()
        } else {
            Sense::click_and_drag()
        };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        let id = response.id;

        let mut state = ui.ctx().data(|d| d.get_temp::<SwitchState>(id).unwrap_or_else(|| SwitchState::new(*self.checked)));

        if !self.disabled {
            if response.is_pointer_button_down_on() {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                    if state.drag_from.is_none() {
                        state.drag_from = Some(if *self.checked { 1.0 } else { 0.0 });
                        state.drag_moved = false;
                        state.drag_start_x = pos.x;
                        state.lift.set(1.0, false, None);
                    } else {
                        let dx = pos.x - state.drag_start_x;
                        if dx.abs() >= 4.0 {
                            state.drag_moved = true;
                        }
                        if state.drag_moved {
                            let val = state.drag_from.unwrap_or(0.0) + dx / TRAVEL;
                            let overshoot = if val < 0.0 {
                                val
                            } else if val > 1.0 {
                                val - 1.0
                            } else {
                                0.0
                            };
                            state.position.set(val.clamp(0.0, 1.0) + overshoot / 22.0, false, None);
                            state.color.set(if val > 0.5 { 1.0 } else { 0.0 }, false, None);
                        }
                    }
                }
            } else if let Some(from) = state.drag_from.take() {
                state.lift.set(0.0, false, None);
                if state.drag_moved {
                    let end_x = ui.ctx().input(|i| i.pointer.interact_pos()).map_or(state.drag_start_x, |p| p.x);
                    let val = from + (end_x - state.drag_start_x) / TRAVEL;
                    let next = val > 0.5;
                    if next != *self.checked {
                        *self.checked = next;
                        response.mark_changed();
                    }
                } else if response.clicked() {
                    *self.checked = !*self.checked;
                    response.mark_changed();
                }
                let target = if *self.checked { 1.0 } else { 0.0 };
                state.position.set(target, false, None);
                state.color.set(target, false, None);
            } else if response.clicked() {
                *self.checked = !*self.checked;
                response.mark_changed();
                let target = if *self.checked { 1.0 } else { 0.0 };
                state.position.set(target, false, None);
                state.color.set(target, false, None);
            } else {
                let target = if *self.checked { 1.0 } else { 0.0 };
                if (state.position.target - target).abs() > 1e-3 {
                    state.position.set(target, false, None);
                    state.color.set(target, false, None);
                }
            }
        } else {
            let target = if *self.checked { 1.0 } else { 0.0 };
            state.position.set(target, true, None);
            state.color.set(target, true, None);
            state.lift.set(0.0, true, None);
        }

        let pos_v = state.position.tick(ui.ctx());
        let col_v = state.color.tick(ui.ctx()).clamp(0.0, 1.0);
        let lift_v = state.lift.tick(ui.ctx()).clamp(0.0, 1.0);
        ui.ctx().data_mut(|d| d.insert_temp(id, state));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let alpha = if self.disabled { 0.45 } else { 1.0 };
            let cr = CornerRadius::same(13);

            let track_color = with_alpha_mul(lerp_color(theme.track, theme.on, col_v), alpha);
            painter.rect_filled(rect, cr, track_color);

            // Thumb: resting scale 0.65 -> lifted scale 0.90 (0.65 + 0.25 * lift)
            let base_w = 34.0;
            let base_h = 34.0;
            let scale = 0.65 + 0.25 * lift_v;
            let thumb_w = base_w * scale;
            let thumb_h = base_h * scale;
            let start_x = rect.left() + 13.0;
            let cx = start_x + pos_v * TRAVEL;
            let thumb_rect = Rect::from_center_size(egui::pos2(cx, rect.center().y), Vec2::new(thumb_w, thumb_h));

            paint_lens(painter, thumb_rect, thumb_h * 0.5, &theme, lift_v, None);

            if response.has_focus() {
                painter.rect_stroke(
                    rect.expand(2.5),
                    CornerRadius::same(15),
                    egui::Stroke::new(2.0, theme.ring),
                    egui::StrokeKind::Outside,
                );
            }
        }

        response
    }
}

use egui::{Color32, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::theme::{with_alpha_mul, GlisseTheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone)]
pub struct RadioItem<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

impl<'a> RadioItem<'a> {
    pub fn new(value: &'a str, label: &'a str) -> Self {
        Self {
            value,
            label,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A macOS-style radio group matching `glisse/src/radio-group.tsx`.
pub struct RadioGroup<'a> {
    pub items: &'a [RadioItem<'a>],
    pub selected: &'a mut Option<String>,
    pub orientation: Orientation,
    pub disabled: bool,
}

impl<'a> RadioGroup<'a> {
    pub fn new(items: &'a [RadioItem<'a>], selected: &'a mut Option<String>) -> Self {
        Self {
            items,
            selected,
            orientation: Orientation::Vertical,
            disabled: false,
        }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let layout = match self.orientation {
            Orientation::Vertical => egui::Layout::top_down(egui::Align::LEFT),
            Orientation::Horizontal => egui::Layout::left_to_right(egui::Align::Center),
        };

        let mut changed = false;
        let inner = ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(10.0);
            for item in self.items {
                let item_disabled = self.disabled || item.disabled;
                let circle_d = 16.0;
                let alpha = if item_disabled { 0.45 } else { 1.0 };
                let galley = ui.painter().layout_no_wrap(
                    item.label.to_owned(),
                    FontId::proportional(14.0),
                    with_alpha_mul(theme.foreground, alpha),
                );
                let total_w = circle_d + 8.0 + galley.size().x;
                let total_h = circle_d.max(galley.size().y).max(20.0);
                let sense = if item_disabled { Sense::hover() } else { Sense::click() };
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), sense);

                if !item_disabled && resp.clicked() {
                    *self.selected = Some(item.value.to_owned());
                    changed = true;
                }

                if ui.is_rect_visible(rect) {
                    let painter = ui.painter();
                    let center = Pos2::new(rect.left() + circle_d * 0.5, rect.center().y);
                    let r = circle_d * 0.5;
                    let is_selected = self.selected.as_deref() == Some(item.value);

                    if is_selected {
                        painter.circle_filled(center, r, with_alpha_mul(theme.fill, alpha));
                        painter.circle_filled(center, 3.0, with_alpha_mul(Color32::WHITE, alpha));
                    } else {
                        let bg = if resp.hovered() && !item_disabled {
                            theme.within_active
                        } else {
                            theme.within
                        };
                        painter.circle_filled(center, r, with_alpha_mul(bg, alpha));
                        painter.circle_stroke(center, r, Stroke::new(1.0, with_alpha_mul(theme.edge, alpha)));
                    }

                    if resp.has_focus() {
                        painter.circle_stroke(center, r + 2.5, Stroke::new(2.0, theme.ring));
                    }

                    let text_pos = Pos2::new(center.x + r + 8.0, rect.center().y - galley.size().y * 0.5);
                    painter.galley(text_pos, galley, Color32::WHITE);
                }
            }
        });

        let mut resp = inner.response;
        if changed {
            resp.mark_changed();
        }
        let _ = StrokeKind::Inside;
        resp
    }
}

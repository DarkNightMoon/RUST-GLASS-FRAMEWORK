use egui::{Color32, CornerRadius, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::theme::{with_alpha_mul, GlisseTheme};

/// A macOS-style checkbox with optional indeterminate state and label, matching `glisse/src/checkbox.tsx`.
pub struct Checkbox<'a> {
    pub checked: &'a mut bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub label: Option<&'a str>,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool) -> Self {
        Self {
            checked,
            indeterminate: false,
            disabled: false,
            label: None,
        }
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let box_size = 16.0;
        let galley = self.label.map(|text| {
            ui.painter().layout_no_wrap(
                text.to_owned(),
                FontId::proportional(14.0),
                if self.disabled { with_alpha_mul(theme.foreground, 0.45) } else { theme.foreground },
            )
        });

        let total_w = box_size + galley.as_ref().map_or(0.0, |g| 8.0 + g.size().x);
        let total_h = box_size.max(galley.as_ref().map_or(0.0, |g| g.size().y)).max(20.0);
        let sense = if self.disabled { Sense::hover() } else { Sense::click() };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(total_w, total_h), sense);

        if !self.disabled && response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let alpha = if self.disabled { 0.45 } else { 1.0 };
            let box_rect = egui::Rect::from_center_size(
                Pos2::new(rect.left() + box_size * 0.5, rect.center().y),
                Vec2::splat(box_size),
            );
            let cr = CornerRadius::same(4);
            let active = *self.checked || self.indeterminate;

            if active {
                painter.rect_filled(box_rect, cr, with_alpha_mul(theme.fill, alpha));
                let stroke = Stroke::new(1.8, with_alpha_mul(Color32::WHITE, alpha));
                if self.indeterminate {
                    let y = box_rect.center().y;
                    painter.line_segment(
                        [Pos2::new(box_rect.left() + 3.5, y), Pos2::new(box_rect.right() - 3.5, y)],
                        stroke,
                    );
                } else {
                    let p1 = Pos2::new(box_rect.left() + 3.5, box_rect.center().y + 0.5);
                    let p2 = Pos2::new(box_rect.left() + 6.5, box_rect.bottom() - 3.8);
                    let p3 = Pos2::new(box_rect.right() - 3.2, box_rect.top() + 4.0);
                    painter.line_segment([p1, p2], stroke);
                    painter.line_segment([p2, p3], stroke);
                }
            } else {
                let bg = if response.hovered() && !self.disabled {
                    theme.within_active
                } else {
                    theme.within
                };
                painter.rect_filled(box_rect, cr, with_alpha_mul(bg, alpha));
                painter.rect_stroke(box_rect, cr, Stroke::new(1.0, with_alpha_mul(theme.edge, alpha)), StrokeKind::Inside);
            }

            if response.has_focus() {
                painter.rect_stroke(box_rect.expand(2.5), CornerRadius::same(6), Stroke::new(2.0, theme.ring), StrokeKind::Outside);
            }

            if let Some(g) = galley {
                let text_pos = Pos2::new(box_rect.right() + 8.0, rect.center().y - g.size().y * 0.5);
                painter.galley(text_pos, g, Color32::WHITE);
            }
        }

        response
    }
}

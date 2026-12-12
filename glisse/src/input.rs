use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2};

use crate::theme::{lerp_color, with_alpha_mul, GlisseTheme, Size};

/// Liquid Glass text input field matching `glisse/src/input.tsx`.
pub struct Input<'a> {
    pub value: &'a mut String,
    pub placeholder: &'a str,
    pub icon: Option<&'a str>,
    pub trailing: Option<&'a str>,
    pub clearable: bool,
    pub size: Size,
    pub disabled: bool,
    pub width: f32,
}

impl<'a> Input<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            placeholder: "",
            icon: None,
            trailing: None,
            clearable: false,
            size: Size::Md,
            disabled: false,
            width: 220.0,
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn trailing(mut self, trailing: &'a str) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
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

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let height = self.size.height();
        let width = self.width.min(ui.available_width()).max(60.0);
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let cr = CornerRadius::same((height * 0.5).round() as u8);
        let alpha = if self.disabled { 0.45 } else { 1.0 };

        let edit_id = response.id.with("edit");
        let has_focus = ui.ctx().memory(|m| m.has_focus(edit_id));
        let hovered = rect.contains(ui.ctx().input(|i| i.pointer.hover_pos()).unwrap_or(Pos2::new(-1.0, -1.0)));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let bg = if has_focus {
                theme.field_glass_active
            } else if hovered && !self.disabled {
                lerp_color(theme.field_glass, theme.field_glass_active, 0.35)
            } else {
                theme.field_glass
            };
            painter.rect_filled(rect, cr, with_alpha_mul(bg, alpha));
            painter.rect_stroke(rect, cr, Stroke::new(1.0, with_alpha_mul(theme.field_outline, alpha)), StrokeKind::Inside);
            crate::optics::paint_specular_rim(painter, rect, height * 0.5, 2.0, theme.field_shine, theme.dark);

            if has_focus {
                painter.rect_stroke(rect.expand(2.0), cr, Stroke::new(2.0, theme.ring), StrokeKind::Outside);
            }
        }

        let font = FontId::proportional(self.size.font_size());
        let mut left_x = rect.left() + 12.0;
        let mut right_x = rect.right() - 10.0;

        if let Some(icon) = self.icon {
            let g = ui.painter().layout_no_wrap(icon.to_owned(), font.clone(), with_alpha_mul(theme.muted, alpha));
            let pos = Pos2::new(left_x, rect.center().y - g.size().y * 0.5);
            let gw = g.size().x;
            ui.painter().galley(pos, g, Color32::WHITE);
            left_x += gw + 6.0;
        }

        if self.clearable && !self.value.is_empty() && !self.disabled {
            let clear_rect = Rect::from_center_size(Pos2::new(right_x - 8.0, rect.center().y), Vec2::splat(16.0));
            let clear_resp = ui.interact(clear_rect, response.id.with("clear"), Sense::click());
            if clear_resp.clicked() {
                self.value.clear();
                response.mark_changed();
            }
            let painter = ui.painter();
            painter.circle_filled(clear_rect.center(), 7.0, theme.muted);
            let x_col = if theme.dark { Color32::BLACK } else { Color32::WHITE };
            painter.line_segment(
                [clear_rect.center() - Vec2::new(3.0, 3.0), clear_rect.center() + Vec2::new(3.0, 3.0)],
                Stroke::new(1.4, x_col),
            );
            painter.line_segment(
                [clear_rect.center() + Vec2::new(-3.0, 3.0), clear_rect.center() + Vec2::new(3.0, -3.0)],
                Stroke::new(1.4, x_col),
            );
            right_x -= 22.0;
        } else if let Some(trailing) = self.trailing {
            let g = ui.painter().layout_no_wrap(trailing.to_owned(), FontId::proportional(12.0), with_alpha_mul(theme.muted, alpha));
            let gw = g.size().x;
            let pos = Pos2::new(right_x - gw, rect.center().y - g.size().y * 0.5);
            ui.painter().galley(pos, g, Color32::WHITE);
            right_x -= gw + 6.0;
        }

        let edit_rect = Rect::from_min_max(
            Pos2::new(left_x, rect.top() + 4.0),
            Pos2::new(right_x.max(left_x + 20.0), rect.bottom() - 4.0),
        );
        let edit_resp = ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
            ui.add_enabled(
                !self.disabled,
                TextEdit::singleline(self.value)
                    .id(edit_id)
                    .frame(egui::Frame::NONE)
                    .font(font)
                    .text_color(with_alpha_mul(theme.foreground, alpha))
                    .hint_text(egui::RichText::new(self.placeholder).color(with_alpha_mul(theme.placeholder, alpha))),
            )
        }).inner;

        if edit_resp.changed() {
            response.mark_changed();
        }

        response
    }
}

use egui::{Color32, CornerRadius, FontId, Pos2, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    theme::{with_alpha_mul, GlisseTheme, Size},
};

#[derive(Debug, Clone)]
pub struct SelectItem<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

impl<'a> SelectItem<'a> {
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

/// A button of glass that shows one choice and pops up the rest, matching `glisse/src/select.tsx`.
pub struct Select<'a> {
    pub items: &'a [SelectItem<'a>],
    pub selected: &'a mut String,
    pub size: Size,
    pub disabled: bool,
    pub width: f32,
}

impl<'a> Select<'a> {
    pub fn new(items: &'a [SelectItem<'a>], selected: &'a mut String) -> Self {
        Self {
            items,
            selected,
            size: Size::Md,
            disabled: false,
            width: 180.0,
        }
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
        let width = self.width.min(ui.available_width()).max(80.0);
        let sense = if self.disabled { Sense::hover() } else { Sense::click() };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        let alpha = if self.disabled { 0.45 } else { 1.0 };

        let active_label = self
            .items
            .iter()
            .find(|it| it.value == *self.selected)
            .map(|it| it.label)
            .unwrap_or(self.selected.as_str());

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            paint_glass(
                painter,
                rect,
                height * 0.5,
                &theme,
                GlassStyle {
                    hovered: !self.disabled && response.hovered(),
                    pressed: !self.disabled && response.is_pointer_button_down_on(),
                    focused: response.has_focus(),
                    shadow_scale: alpha,
                    ..Default::default()
                },
            );

            let font = FontId::proportional(self.size.font_size());
            let fg = with_alpha_mul(theme.foreground, alpha);
            let galley = painter.layout_no_wrap(active_label.to_owned(), font, fg);
            painter.galley(Pos2::new(rect.left() + 14.0, rect.center().y - galley.size().y * 0.5), galley, Color32::WHITE);

            // Double chevron (matching select.tsx `m5 6.5 3-3 3 3M5 9.5l3 3 3-3`)
            let cx = rect.right() - 16.0;
            let cy = rect.center().y;
            let stroke = Stroke::new(1.4, with_alpha_mul(theme.muted, alpha));
            painter.line_segment([Pos2::new(cx - 3.0, cy - 1.5), Pos2::new(cx, cy - 4.5)], stroke);
            painter.line_segment([Pos2::new(cx, cy - 4.5), Pos2::new(cx + 3.0, cy - 1.5)], stroke);
            painter.line_segment([Pos2::new(cx - 3.0, cy + 1.5), Pos2::new(cx, cy + 4.5)], stroke);
            painter.line_segment([Pos2::new(cx, cy + 4.5), Pos2::new(cx + 3.0, cy + 1.5)], stroke);
        }

        if !self.disabled {
            Popup::menu(&response)
                .close_behavior(PopupCloseBehavior::CloseOnClick)
                .show(|ui| {
                    ui.set_min_width(width - 16.0);
                    for item in self.items {
                        let is_sel = item.value == *self.selected;
                        let item_sense = if item.disabled { Sense::hover() } else { Sense::click() };
                        let (item_rect, item_resp) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(120.0), 28.0), item_sense);
                        if !item.disabled && item_resp.clicked() {
                            *self.selected = item.value.to_owned();
                            response.mark_changed();
                        }
                        if ui.is_rect_visible(item_rect) {
                            let p = ui.painter();
                            if item_resp.hovered() && !item.disabled {
                                p.rect_filled(item_rect, CornerRadius::same(8), theme.hover);
                            }
                            let item_alpha = if item.disabled { 0.4 } else { 1.0 };
                            let col = with_alpha_mul(theme.foreground, item_alpha);
                            if is_sel {
                                let g = p.layout_no_wrap("✓".to_owned(), FontId::proportional(13.0), col);
                                p.galley(Pos2::new(item_rect.left() + 8.0, item_rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
                            }
                            let lg = p.layout_no_wrap(item.label.to_owned(), FontId::proportional(14.0), col);
                            p.galley(Pos2::new(item_rect.left() + 26.0, item_rect.center().y - lg.size().y * 0.5), lg, Color32::WHITE);
                        }
                    }
                });
        }

        let _ = Rect::ZERO;
        response
    }
}

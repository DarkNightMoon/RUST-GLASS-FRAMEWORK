use egui::{Color32, CornerRadius, FontId, Pos2, Popup, PopupCloseBehavior, Response, Sense, TextEdit, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    theme::{with_alpha_mul, GlisseTheme, Size},
};

#[derive(Debug, Clone)]
pub struct ComboboxItem<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

impl<'a> ComboboxItem<'a> {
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

/// Searchable Liquid Glass combobox matching `glisse/src/combobox.tsx`.
pub struct Combobox<'a> {
    pub items: &'a [ComboboxItem<'a>],
    pub selected: &'a mut Option<String>,
    pub placeholder: &'a str,
    pub size: Size,
    pub disabled: bool,
    pub width: f32,
}

impl<'a> Combobox<'a> {
    pub fn new(items: &'a [ComboboxItem<'a>], selected: &'a mut Option<String>) -> Self {
        Self {
            items,
            selected,
            placeholder: "Select…",
            size: Size::Md,
            disabled: false,
            width: 220.0,
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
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
        let width = self.width.min(ui.available_width()).max(100.0);
        let sense = if self.disabled { Sense::hover() } else { Sense::click() };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        let id = response.id;
        let query_id = id.with("query");
        let alpha = if self.disabled { 0.45 } else { 1.0 };

        let display = self
            .selected
            .as_deref()
            .and_then(|v| self.items.iter().find(|it| it.value == v).map(|it| it.label))
            .unwrap_or(self.placeholder);
        let is_placeholder = self.selected.is_none();

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            paint_glass(
                p,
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
            let fg = with_alpha_mul(if is_placeholder { theme.placeholder } else { theme.foreground }, alpha);
            let g = p.layout_no_wrap(display.to_owned(), FontId::proportional(self.size.font_size()), fg);
            p.galley(Pos2::new(rect.left() + 14.0, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);

            let cg = p.layout_no_wrap("⌄".to_owned(), FontId::proportional(14.0), with_alpha_mul(theme.muted, alpha));
            p.galley(Pos2::new(rect.right() - 20.0, rect.center().y - cg.size().y * 0.5), cg, Color32::WHITE);
        }

        if !self.disabled {
            Popup::menu(&response)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_min_width(width - 16.0);
                    let mut query = ui.ctx().data(|d| d.get_temp::<String>(query_id).unwrap_or_default());
                    ui.add(
                        TextEdit::singleline(&mut query)
                            .hint_text("Filter…")
                            .desired_width(width - 24.0),
                    );
                    let q_lower = query.to_lowercase();
                    ui.ctx().data_mut(|d| d.insert_temp(query_id, query));
                    ui.separator();

                    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        let mut any = false;
                        for item in self.items {
                            if !q_lower.is_empty() && !item.label.to_lowercase().contains(&q_lower) {
                                continue;
                            }
                            any = true;
                            let is_sel = self.selected.as_deref() == Some(item.value);
                            let item_sense = if item.disabled { Sense::hover() } else { Sense::click() };
                            let (ir, iresp) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(120.0), 28.0), item_sense);
                            if !item.disabled && iresp.clicked() {
                                *self.selected = Some(item.value.to_owned());
                                response.mark_changed();
                                ui.ctx().data_mut(|d| d.insert_temp(query_id, String::new()));
                                ui.close();
                            }
                            if ui.is_rect_visible(ir) {
                                let p = ui.painter();
                                if iresp.hovered() && !item.disabled {
                                    p.rect_filled(ir, CornerRadius::same(8), theme.hover);
                                }
                                let ia = if item.disabled { 0.4 } else { 1.0 };
                                let col = with_alpha_mul(theme.foreground, ia);
                                if is_sel {
                                    let cg = p.layout_no_wrap("✓".to_owned(), FontId::proportional(13.0), col);
                                    p.galley(Pos2::new(ir.left() + 8.0, ir.center().y - cg.size().y * 0.5), cg, Color32::WHITE);
                                }
                                let lg = p.layout_no_wrap(item.label.to_owned(), FontId::proportional(13.5), col);
                                p.galley(Pos2::new(ir.left() + 26.0, ir.center().y - lg.size().y * 0.5), lg, Color32::WHITE);
                            }
                        }
                        if !any {
                            ui.label(egui::RichText::new("No matches").color(theme.muted));
                        }
                    });
                });
        }

        response
    }
}

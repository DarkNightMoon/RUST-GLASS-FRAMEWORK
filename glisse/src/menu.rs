use egui::{Color32, CornerRadius, FontId, Pos2, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::{
    button::Button,
    optics::{paint_glass, GlassStyle},
    theme::{with_alpha_mul, GlisseTheme},
};

#[derive(Debug, Clone)]
pub struct MenuItem<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    pub shortcut: Option<&'a str>,
    pub destructive: bool,
    pub disabled: bool,
    pub checked: bool,
}

impl<'a> MenuItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            checked: false,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

#[derive(Debug, Clone)]
pub enum MenuEntry<'a> {
    Item(MenuItem<'a>),
    Separator,
    Label(&'a str),
}

/// Shared row renderer for `Menu` and `ContextMenu`.
pub fn render_menu_rows<'a>(ui: &mut Ui, entries: &[MenuEntry<'a>], theme: &GlisseTheme) -> Option<usize> {
    let mut clicked_idx = None;
    let width = ui.available_width().max(180.0);

    for (i, entry) in entries.iter().enumerate() {
        match entry {
            MenuEntry::Separator => {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 9.0), Sense::hover());
                let y = rect.center().y;
                ui.painter().line_segment(
                    [Pos2::new(rect.left() + 8.0, y), Pos2::new(rect.right() - 8.0, y)],
                    Stroke::new(1.0, theme.separator),
                );
            }
            MenuEntry::Label(text) => {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
                let g = ui.painter().layout_no_wrap((*text).to_owned(), FontId::proportional(11.5), theme.muted);
                ui.painter().galley(Pos2::new(rect.left() + 10.0, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
            }
            MenuEntry::Item(item) => {
                let sense = if item.disabled { Sense::hover() } else { Sense::click() };
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 28.0), sense);
                if !item.disabled && resp.clicked() {
                    clicked_idx = Some(i);
                }
                if ui.is_rect_visible(rect) {
                    let p = ui.painter();
                    if resp.hovered() && !item.disabled {
                        p.rect_filled(rect, CornerRadius::same(8), theme.hover);
                    }
                    let alpha = if item.disabled { 0.4 } else { 1.0 };
                    let fg = if item.destructive {
                        with_alpha_mul(theme.destructive, alpha)
                    } else {
                        with_alpha_mul(theme.foreground, alpha)
                    };

                    let mut x = rect.left() + 10.0;
                    if item.checked {
                        let cg = p.layout_no_wrap("✓".to_owned(), FontId::proportional(13.0), fg);
                        p.galley(Pos2::new(x, rect.center().y - cg.size().y * 0.5), cg, Color32::WHITE);
                    }
                    x += 16.0;

                    if let Some(icon) = item.icon {
                        let ig = p.layout_no_wrap(icon.to_owned(), FontId::proportional(13.0), fg);
                        let iw = ig.size().x;
                        p.galley(Pos2::new(x, rect.center().y - ig.size().y * 0.5), ig, Color32::WHITE);
                        x += iw + 6.0;
                    }

                    let lg = p.layout_no_wrap(item.label.to_owned(), FontId::proportional(13.5), fg);
                    p.galley(Pos2::new(x, rect.center().y - lg.size().y * 0.5), lg, Color32::WHITE);

                    if let Some(sc) = item.shortcut {
                        let sg = p.layout_no_wrap(sc.to_owned(), FontId::proportional(12.0), with_alpha_mul(theme.muted, alpha));
                        p.galley(Pos2::new(rect.right() - 10.0 - sg.size().x, rect.center().y - sg.size().y * 0.5), sg, Color32::WHITE);
                    }
                }
            }
        }
    }

    let _ = Rect::ZERO;
    clicked_idx
}

/// Liquid Glass pull-down menu matching `glisse/src/menu.tsx`.
pub struct Menu<'a> {
    pub items: &'a [MenuEntry<'a>],
    pub icon: &'a str,
}

impl<'a> Menu<'a> {
    pub fn new(items: &'a [MenuEntry<'a>]) -> Self {
        Self { items, icon: "•••" }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// Show the menu trigger button and popup; returns the index into `items` if an item was selected.
    pub fn show(self, ui: &mut Ui) -> (Response, Option<usize>) {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let trigger = Button::icon_only(self.icon).show(ui);
        let mut selected = None;

        Popup::menu(&trigger)
            .close_behavior(PopupCloseBehavior::CloseOnClick)
            .show(|ui| {
                let rect = ui.max_rect();
                paint_glass(ui.painter(), rect.expand(4.0), 14.0, &theme, GlassStyle::default());
                selected = render_menu_rows(ui, self.items, &theme);
            });

        (trigger, selected)
    }
}

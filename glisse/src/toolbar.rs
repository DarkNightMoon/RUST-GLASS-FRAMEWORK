use egui::{Color32, FontId, Pos2, Response, Sense, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    theme::{with_alpha_mul, GlisseTheme},
};

#[derive(Debug, Clone)]
pub struct ToolbarItem<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    pub disabled: bool,
    pub pressed: bool,
}

impl<'a> ToolbarItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            disabled: false,
            pressed: false,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }
}

pub enum ToolbarEntry<'a> {
    Group(Vec<ToolbarItem<'a>>),
    Title { title: &'a str, subtitle: Option<&'a str> },
    Spacer,
}

/// A window's title in its toolbar, matching `glisse/src/toolbar.tsx`.
pub struct ToolbarTitle<'a> {
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
}

impl<'a> ToolbarTitle<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title, subtitle: None }
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let tg = ui.painter().layout_no_wrap(self.title.to_owned(), FontId::proportional(14.0), theme.foreground);
        let sg = self.subtitle.map(|s| ui.painter().layout_no_wrap(s.to_owned(), FontId::proportional(11.0), theme.muted));
        let w = tg.size().x.max(sg.as_ref().map_or(0.0, |g| g.size().x));
        let h = tg.size().y + sg.as_ref().map_or(0.0, |g| g.size().y + 1.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h.max(28.0)), Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let top_y = rect.center().y - h * 0.5;
            p.galley(Pos2::new(rect.left(), top_y), tg, Color32::WHITE);
            if let Some(sg) = sg {
                p.galley(Pos2::new(rect.left(), top_y + 16.0), sg, Color32::WHITE);
            }
        }
        resp
    }
}

/// Liquid Glass toolbar with grouped buttons, titles, and spacers, matching `glisse/src/toolbar.tsx`.
pub struct Toolbar<'a> {
    pub entries: Vec<ToolbarEntry<'a>>,
}

impl<'a> Toolbar<'a> {
    pub fn new(entries: Vec<ToolbarEntry<'a>>) -> Self {
        Self { entries }
    }

    /// Show the toolbar; returns the `(group_index, item_index)` of any clicked item.
    pub fn show(self, ui: &mut Ui) -> Option<(usize, usize)> {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let mut clicked = None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for (gi, entry) in self.entries.into_iter().enumerate() {
                match entry {
                    ToolbarEntry::Spacer => {
                        ui.add_space(ui.available_width().max(8.0) * 0.25);
                    }
                    ToolbarEntry::Title { title, subtitle } => {
                        let mut t = ToolbarTitle::new(title);
                        if let Some(s) = subtitle {
                            t = t.subtitle(s);
                        }
                        t.show(ui);
                    }
                    ToolbarEntry::Group(items) => {
                        let h = 34.0;
                        let item_widths: Vec<f32> = items
                            .iter()
                            .map(|it| {
                                let label = it.icon.unwrap_or(it.label);
                                let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(14.0), theme.foreground);
                                (g.size().x + 20.0).max(h)
                            })
                            .collect();
                        let total_w: f32 = item_widths.iter().sum();
                        let (group_rect, _) = ui.allocate_exact_size(Vec2::new(total_w.max(h), h), Sense::hover());

                        paint_glass(ui.painter(), group_rect, h * 0.5, &theme, GlassStyle::default());

                        let mut x = group_rect.left();
                        for (ii, (item, w)) in items.iter().zip(item_widths).enumerate() {
                            let item_rect = egui::Rect::from_min_size(Pos2::new(x, group_rect.top()), Vec2::new(w, h));
                            let sense = if item.disabled { Sense::hover() } else { Sense::click() };
                            let resp = ui.interact(item_rect, ui.next_auto_id(), sense);
                            if !item.disabled && resp.clicked() {
                                clicked = Some((gi, ii));
                            }
                            if ui.is_rect_visible(item_rect) {
                                let p = ui.painter();
                                if item.pressed {
                                    p.rect_filled(item_rect.shrink(3.0), egui::CornerRadius::same(14), theme.selection);
                                } else if resp.hovered() && !item.disabled {
                                    p.rect_filled(item_rect.shrink(3.0), egui::CornerRadius::same(14), theme.hover);
                                }
                                let alpha = if item.disabled { 0.4 } else { 1.0 };
                                let col = with_alpha_mul(if item.pressed { theme.fill } else { theme.foreground }, alpha);
                                let text = item.icon.unwrap_or(item.label);
                                let g = p.layout_no_wrap(text.to_owned(), FontId::proportional(14.0), col);
                                p.galley(item_rect.center() - g.size() * 0.5, g, Color32::WHITE);
                            }
                            x += w;
                        }
                    }
                }
            }
        });

        clicked
    }
}

use egui::{Color32, CornerRadius, FontId, Pos2, Response, Sense, Stroke, Ui, Vec2};

use crate::{
    button::Button,
    optics::{paint_glass, GlassStyle},
    spring::Spring,
    theme::{with_alpha_mul, GlisseTheme, Size},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}

/// Persistent state for a `Sidebar`, matching `useSidebar()` in `glisse/src/sidebar.tsx`.
#[derive(Debug, Clone)]
pub struct SidebarState {
    pub open: bool,
    pub collapsible: SidebarCollapsible,
    pub expanded_width: f32,
    pub icon_width: f32,
    width_spring: Spring,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self::new(true)
    }
}

impl SidebarState {
    pub fn new(open: bool) -> Self {
        let expanded_width = 240.0;
        let initial = if open { expanded_width } else { 0.0 };
        Self {
            open,
            collapsible: SidebarCollapsible::Offcanvas,
            expanded_width,
            icon_width: 52.0,
            width_spring: Spring::new(initial, 500.0, 42.0),
        }
    }

    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn expanded_width(mut self, width: f32) -> Self {
        self.expanded_width = width;
        self
    }

    pub fn toggle(&mut self) {
        if self.collapsible != SidebarCollapsible::None {
            self.open = !self.open;
        }
    }
}

/// Button that toggles a `SidebarState`, matching `SidebarTrigger` in `glisse/src/sidebar.tsx`.
pub struct SidebarTrigger;

impl SidebarTrigger {
    pub fn show(ui: &mut Ui, state: &mut SidebarState) -> Response {
        let resp = Button::icon_only("☰").size(Size::Sm).show(ui);
        if resp.clicked() {
            state.toggle();
        }
        resp
    }
}

/// Liquid Glass sidebar panel matching `glisse/src/sidebar.tsx`.
pub struct Sidebar;

impl Sidebar {
    pub fn show(
        ui: &mut Ui,
        state: &mut SidebarState,
        add_contents: impl FnOnce(&mut Ui, bool),
    ) {
        let target_w = if state.open {
            state.expanded_width
        } else {
            match state.collapsible {
                SidebarCollapsible::Offcanvas => 0.0,
                SidebarCollapsible::Icon => state.icon_width,
                SidebarCollapsible::None => state.expanded_width,
            }
        };
        state.width_spring.set(target_w, false, None);
        let current_w = state.width_spring.tick(ui.ctx()).max(0.0);

        if current_w < 2.0 {
            return;
        }

        let theme = GlisseTheme::from_ctx(ui.ctx());
        let icon_mode = !state.open && state.collapsible == SidebarCollapsible::Icon;
        let avail_h = ui.available_height().max(200.0);

        ui.allocate_ui(Vec2::new(current_w, avail_h), |ui| {
            let rect = ui.available_rect_before_wrap();
            let panel_rect = egui::Rect::from_min_size(rect.min, Vec2::new(current_w, avail_h));
            paint_glass(
                ui.painter(),
                panel_rect,
                16.0,
                &theme,
                GlassStyle {
                    tint: Some(theme.sidebar_glass),
                    ..Default::default()
                },
            );

            egui::Frame::NONE.inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width((current_w - 20.0).max(16.0));
                add_contents(ui, icon_mode);
            });
        });
    }

    pub fn group_label(ui: &mut Ui, label: &str, icon_mode: bool) {
        if icon_mode {
            return;
        }
        let theme = GlisseTheme::from_ctx(ui.ctx());
        ui.add_space(6.0);
        ui.label(egui::RichText::new(label).size(11.5).strong().color(theme.muted));
    }

    pub fn separator(ui: &mut Ui) {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
        let y = rect.center().y;
        ui.painter().line_segment(
            [Pos2::new(rect.left() + 4.0, y), Pos2::new(rect.right() - 4.0, y)],
            Stroke::new(1.0, theme.separator),
        );
    }

    pub fn menu_button(
        ui: &mut Ui,
        label: &str,
        icon: Option<&str>,
        badge: Option<&str>,
        active: bool,
        icon_mode: bool,
    ) -> Response {
        let theme = GlisseTheme::from_ctx(ui.ctx());
        let h = 32.0;
        let w = ui.available_width().max(h);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            if active {
                p.rect_filled(rect, CornerRadius::same(10), theme.selection);
            } else if resp.hovered() {
                p.rect_filled(rect, CornerRadius::same(10), theme.hover);
            }
            let fg = if active { theme.fill } else { theme.foreground };
            let mut x = rect.left() + 10.0;
            if let Some(ic) = icon {
                let ig = p.layout_no_wrap(ic.to_owned(), FontId::proportional(14.0), fg);
                let iw = ig.size().x;
                let ix = if icon_mode { rect.center().x - iw * 0.5 } else { x };
                p.galley(Pos2::new(ix, rect.center().y - ig.size().y * 0.5), ig, Color32::WHITE);
                x += iw + 8.0;
            }
            if !icon_mode {
                let lg = p.layout_no_wrap(label.to_owned(), FontId::proportional(13.5), fg);
                p.galley(Pos2::new(x, rect.center().y - lg.size().y * 0.5), lg, Color32::WHITE);
                if let Some(b) = badge {
                    let bg = p.layout_no_wrap(b.to_owned(), FontId::proportional(11.5), with_alpha_mul(theme.muted, 0.9));
                    p.galley(Pos2::new(rect.right() - 10.0 - bg.size().x, rect.center().y - bg.size().y * 0.5), bg, Color32::WHITE);
                }
            }
        }
        resp
    }
}

use egui::{Color32, Context, Id, Key, Order, RichText, Sense, Ui, Vec2};

use crate::{
    optics::{paint_glass, GlassStyle},
    spring::Spring,
    theme::{with_alpha_mul, GlisseTheme},
};

/// Liquid Glass alert / confirmation dialog with scrim and spring entrance,
/// matching `glisse/src/dialog.tsx`.
pub struct Dialog<'a> {
    pub open: &'a mut bool,
    pub title: Option<&'a str>,
    pub description: Option<&'a str>,
    pub dismissible: bool,
    pub width: f32,
}

impl<'a> Dialog<'a> {
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            title: None,
            description: None,
            dismissible: true,
            width: 340.0,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(
        self,
        ctx: &Context,
        id_source: impl egui::AsIdSalt,
        add_contents: impl FnOnce(&mut Ui),
    ) {
        let id = Id::NULL.with(id_source);
        let spring_id = id.with("open_spring");
        let mut spring = ctx.data(|d| d.get_temp::<Spring>(spring_id).unwrap_or_else(|| Spring::new(0.0, 420.0, 34.0)));
        spring.set(if *self.open { 1.0 } else { 0.0 }, false, None);
        let t = spring.tick(ctx).clamp(0.0, 1.0);
        ctx.data_mut(|d| d.insert_temp(spring_id, spring));

        if !*self.open && t <= 0.01 {
            return;
        }

        if self.dismissible && *self.open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            *self.open = false;
        }

        let theme = GlisseTheme::from_ctx(ctx);
        let screen = ctx.input(|i| i.content_rect());

        // Scrim
        let scrim_area = egui::Area::new(id.with("scrim"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    screen,
                    0.0,
                    with_alpha_mul(Color32::from_rgba_unmultiplied(0, 0, 0, 95), t),
                );
                if self.dismissible && resp.clicked() {
                    *self.open = false;
                }
            });
        let _ = scrim_area;

        // Card
        egui::Area::new(id.with("card"))
            .order(Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(self.width);
                let prev_id = id.with("prev_rect");
                if let Some(prev) = ctx.data(|d| d.get_temp::<egui::Rect>(prev_id)) {
                    let scale = 0.92 + 0.08 * t;
                    let scaled = egui::Rect::from_center_size(prev.center(), prev.size() * scale);
                    paint_glass(
                        ui.painter(),
                        scaled,
                        24.0,
                        &theme,
                        GlassStyle {
                            shadow_scale: t,
                            ..Default::default()
                        },
                    );
                } else {
                    ctx.request_repaint();
                }

                let frame_resp = egui::Frame::NONE.inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        if let Some(title) = self.title {
                            ui.label(RichText::new(title).size(17.0).strong().color(theme.foreground));
                        }
                        if let Some(desc) = self.description {
                            ui.label(RichText::new(desc).size(13.5).color(theme.muted));
                        }
                        add_contents(ui);
                    });
                });
                ctx.data_mut(|d| d.insert_temp(prev_id, frame_resp.response.rect));
            });
    }
}

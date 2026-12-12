use egui::{Color32, Context, Id, Key, Order, RichText, Sense, Ui, Vec2};

use crate::{
    button::Button,
    optics::{paint_glass, GlassStyle},
    spring::Spring,
    theme::{with_alpha_mul, GlisseTheme, Size},
};

/// Liquid Glass modal sheet with header bar, optional close/action buttons, scrollable body,
/// and footer, matching `glisse/src/modal.tsx`.
pub struct Modal<'a> {
    pub open: &'a mut bool,
    pub title: Option<&'a str>,
    pub close_button: bool,
    pub action_label: Option<&'a str>,
    pub dismissible: bool,
    pub size: Size,
    pub width: f32,
}

impl<'a> Modal<'a> {
    pub fn new(open: &'a mut bool) -> Self {
        Self {
            open,
            title: None,
            close_button: true,
            action_label: None,
            dismissible: true,
            size: Size::Md,
            width: 440.0,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    pub fn action_label(mut self, label: &'a str) -> Self {
        self.action_label = Some(label);
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Show the modal; returns `true` if the optional `action_label` button was clicked.
    pub fn show(
        self,
        ctx: &Context,
        id_source: impl egui::AsIdSalt,
        body: impl FnOnce(&mut Ui),
    ) -> bool {
        let id = Id::NULL.with(id_source);
        let spring_id = id.with("open_spring");
        let mut spring = ctx.data(|d| d.get_temp::<Spring>(spring_id).unwrap_or_else(|| Spring::new(0.0, 420.0, 34.0)));
        spring.set(if *self.open { 1.0 } else { 0.0 }, false, None);
        let t = spring.tick(ctx).clamp(0.0, 1.0);
        ctx.data_mut(|d| d.insert_temp(spring_id, spring));

        if !*self.open && t <= 0.01 {
            return false;
        }

        if self.dismissible && *self.open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            *self.open = false;
        }

        let theme = GlisseTheme::from_ctx(ctx);
        let screen = ctx.input(|i| i.content_rect());
        let mut action_clicked = false;

        egui::Area::new(id.with("scrim"))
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

        egui::Area::new(id.with("card"))
            .order(Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(self.width.min(screen.width() - 32.0));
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

                let frame_resp = egui::Frame::NONE.inner_margin(egui::Margin::same(16)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if self.close_button {
                            if Button::icon_only("✕").size(self.size).show(ui).clicked() {
                                *self.open = false;
                            }
                        }
                        ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                            if let Some(title) = self.title {
                                ui.label(RichText::new(title).size(16.0).strong().color(theme.foreground));
                            }
                        });
                        if let Some(act) = self.action_label {
                            if Button::new(act)
                                .variant(crate::button::ButtonVariant::Filled)
                                .size(self.size)
                                .show(ui)
                                .clicked()
                            {
                                action_clicked = true;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    egui::ScrollArea::vertical().max_height((screen.height() * 0.65).max(160.0)).show(ui, body);
                });
                ctx.data_mut(|d| d.insert_temp(prev_id, frame_resp.response.rect));
            });

        action_clicked
    }
}

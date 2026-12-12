use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, TextureHandle, TextureOptions, Vec2};
use glisse::{
    optics::{paint_refracted_glass, GlassBackdrop, GlassStyle},
    press::{Feel, PressState},
    GlassVariant, GlisseTheme,
};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 440.0])
            .with_title("Glisse — Draggable Liquid Glass Pill"),
        ..Default::default()
    };

    eframe::run_native(
        "Glisse Pill Test",
        options,
        Box::new(|_cc| Ok(Box::new(PillApp::default()))),
    )
}

struct PillApp {
    pill_pos: Option<Pos2>,
    dark_mode: bool,
    clear_variant: bool,
    clicks: u32,
    backdrop: Option<(bool, Vec2, GlassBackdrop, TextureHandle)>,
}

impl Default for PillApp {
    fn default() -> Self {
        Self {
            pill_pos: None,
            dark_mode: false,
            clear_variant: false,
            clicks: 0,
            backdrop: None,
        }
    }
}

fn build_backdrop(ctx: &egui::Context, size: Vec2, dark: bool) -> (GlassBackdrop, TextureHandle) {
    let w = (size.x.round() as usize).max(64);
    let h = (size.y.round() as usize).max(64);
    let bg = if dark {
        Color32::from_rgb(16, 18, 26)
    } else {
        Color32::from_rgb(235, 240, 248)
    };

    let mut bd = GlassBackdrop::new(w, h, bg);

    // Crisp grid lines so bevel refraction & zoom are unmistakably visible
    let grid_col = if dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 24)
    };
    bd.draw_grid(28.0, grid_col);

    // Vibrant overlapping shapes
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    bd.fill_circle(Pos2::new(cx - 135.0, cy - 60.0), 115.0, Color32::from_rgba_unmultiplied(45, 135, 255, 210));
    bd.fill_circle(Pos2::new(cx + 115.0, cy + 45.0), 125.0, Color32::from_rgba_unmultiplied(255, 75, 135, 200));
    bd.fill_circle(Pos2::new(cx - 10.0, cy + 90.0), 95.0, Color32::from_rgba_unmultiplied(50, 215, 160, 190));
    bd.fill_circle(Pos2::new(cx + 35.0, cy - 85.0), 68.0, Color32::from_rgba_unmultiplied(255, 185, 55, 200));

    // High-contrast diagonal accent bars to show chromatic dispersion fringes
    for i in 0..5 {
        let x = cx - 180.0 + i as f32 * 85.0;
        bd.fill_rect(
            Rect::from_min_size(Pos2::new(x, cy - 18.0), Vec2::new(14.0, 36.0)),
            if dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 180)
            } else {
                Color32::from_rgba_unmultiplied(20, 24, 38, 175)
            },
        );
    }

    bd.rebuild_mips();
    let tex = ctx.load_texture("pill_backdrop", bd.to_color_image(), TextureOptions::LINEAR);
    (bd, tex)
}

impl eframe::App for PillApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        GlisseTheme::set_on_ctx(&ctx, if self.dark_mode { GlisseTheme::DARK } else { GlisseTheme::LIGHT });
        let theme = GlisseTheme::from_ctx(&ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let screen = ui.available_rect_before_wrap();
                let need_rebuild = match &self.backdrop {
                    Some((d, sz, _, _)) => *d != self.dark_mode || (*sz - screen.size()).length() > 1.0,
                    None => true,
                };
                if need_rebuild {
                    let (bd, tex) = build_backdrop(&ctx, screen.size(), self.dark_mode);
                    self.backdrop = Some((self.dark_mode, screen.size(), bd, tex));
                }

                let (_, _, ref backdrop, ref bg_tex) = *self.backdrop.as_ref().unwrap();
                ui.painter().image(
                    bg_tex.id(),
                    screen,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );

                // Top-left controls
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(screen.shrink(16.0)),
                    |ui| {
                        ui.horizontal(|ui| {
                            if glisse::Button::new(if self.dark_mode { "Light" } else { "Dark" })
                                .size(glisse::Size::Sm)
                                .show(ui)
                                .clicked()
                            {
                                self.dark_mode = !self.dark_mode;
                            }
                            if glisse::Button::new(if self.clear_variant { "Clear Glass" } else { "Regular Glass" })
                                .size(glisse::Size::Sm)
                                .show(ui)
                                .clicked()
                            {
                                self.clear_variant = !self.clear_variant;
                            }
                            ui.label(
                                egui::RichText::new(format!("Drag the ~1\" pill  •  Clicks: {}", self.clicks))
                                    .size(13.0)
                                    .color(theme.foreground),
                            );
                        });
                    },
                );

                // ~1 inch pill (96 x 34 px at standard 96 DPI)
                let pill_size = Vec2::new(96.0, 34.0);
                let center = self.pill_pos.get_or_insert_with(|| screen.center());
                let rest_rect = Rect::from_center_size(*center, pill_size);

                let id = ui.make_persistent_id("draggable_glass_pill");
                let resp = ui.interact(rest_rect, id, Sense::click_and_drag());

                if resp.dragged() {
                    *center += resp.drag_delta();
                    let half = pill_size * 0.5;
                    center.x = center.x.clamp(screen.left() + half.x, screen.right() - half.x);
                    center.y = center.y.clamp(screen.top() + half.y, screen.bottom() - half.y);
                } else if resp.clicked() {
                    self.clicks += 1;
                }

                // Glisse press & drag stretch spring physics
                let xform = PressState::update(&ctx, id.with("press"), &resp, true, true, Feel::POINTER);
                let drawn_rect = xform.apply(Rect::from_center_size(*center, pill_size));
                let radius = drawn_rect.height() * 0.5;

                // Real-time Liquid Glass refraction + frost blur + chromatic dispersion + specular rim
                paint_refracted_glass(
                    &ctx,
                    ui.painter(),
                    id,
                    backdrop,
                    screen.min,
                    drawn_rect,
                    radius,
                    &theme,
                    GlassStyle {
                        variant: if self.clear_variant {
                            GlassVariant::Clear
                        } else {
                            GlassVariant::Regular
                        },
                        hovered: resp.hovered(),
                        pressed: xform.pressed,
                        focused: resp.has_focus(),
                        pointer_uv: xform.pointer_uv,
                        ..Default::default()
                    },
                );

                let label = ui.painter().layout_no_wrap(
                    "Glass Pill".to_owned(),
                    FontId::proportional(13.5),
                    theme.foreground,
                );
                ui.painter().galley(
                    drawn_rect.center() - label.size() * 0.5,
                    label,
                    Color32::WHITE,
                );
            });
    }
}

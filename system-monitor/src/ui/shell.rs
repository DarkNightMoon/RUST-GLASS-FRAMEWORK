use crate::metrics::snapshot::Snapshot;
use crate::ui::views::View;
use crate::ui::views::{
    cpu, dashboard, disk, memory, network, processes,
};
use crate::ui::widgets::optical_glass::{OpticalGlassBackdrop, paint_optical_glass_box, SharedBackdrop};
use egui::{Color32, Frame, Pos2, RichText, Ui, Vec2};
use glisse::{
    Button, Glass, GlisseTheme, GlassVariant, Size, Sidebar, Switch,
};
use std::sync::{Arc, Mutex};
use sysinfo::System;

const HISTORY_LEN: usize = 120;

pub struct Shell {
    pub view: View,
    pub settings_state: Arc<Mutex<bool>>,
    pub show_settings: bool,
    pub backdrop: SharedBackdrop,
    cpu_hist: Vec<f32>,
    mem_hist: Vec<f32>,
    per_core_hist: Vec<Vec<f32>>,
}

impl Shell {
    pub fn new(settings_state: Arc<Mutex<bool>>) -> Self {
        Self {
            view: View::Dashboard,
            settings_state,
            show_settings: false,
            backdrop: SharedBackdrop::new(),
            cpu_hist: Vec::new(),
            mem_hist: Vec::new(),
            per_core_hist: Vec::new(),
        }
    }

    fn dark_mode(&self) -> bool {
        *self.settings_state.lock().unwrap()
    }

    fn update_history(&mut self, snapshot: &Snapshot) {
        self.cpu_hist.push(snapshot.cpu_total_percent);
        if self.cpu_hist.len() > HISTORY_LEN {
            self.cpu_hist.drain(..self.cpu_hist.len() - HISTORY_LEN);
        }

        self.mem_hist.push(snapshot.memory_percent);
        if self.mem_hist.len() > HISTORY_LEN {
            self.mem_hist.drain(..self.mem_hist.len() - HISTORY_LEN);
        }

        let n = snapshot.cpu_per_core.len();
        if self.per_core_hist.len() != n {
            self.per_core_hist = (0..n).map(|_| Vec::new()).collect();
        }
        for (i, &pct) in snapshot.cpu_per_core.iter().enumerate() {
            let hist = &mut self.per_core_hist[i];
            hist.push(pct);
            if hist.len() > HISTORY_LEN {
                hist.drain(..hist.len() - HISTORY_LEN);
            }
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        theme: &GlisseTheme,
        snapshot: &Snapshot,
        kill_sys: &mut System,
    ) -> bool {
        self.update_history(snapshot);

        // Build / update the optical glass backdrop for this frame.
        let screen_rect = ui.available_rect_before_wrap();
        let screen_size = screen_rect.size();
        let bg_color = if self.dark_mode() {
            Color32::from_rgb(16, 18, 26)
        } else {
            Color32::from_rgb(242, 243, 247)
        };
        let backdrop = self.backdrop.get_or_create(screen_size, bg_color);
        let backdrop_origin = screen_rect.min;

        let mut close_settings = false;

        egui::CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            // Root glass surface — the entire window background is Liquid Glass.
            // This refracts the backdrop (window color + pattern) through real
            // optical displacement, chromatic dispersion, and rim lighting.
            let root_glass = Glass::new()
                .variant(GlassVariant::Regular)
                .corner_radius(0.0)
                .padding(egui::Margin::same(0));
            paint_optical_glass_box(
                ctx,
                ui,
                "root_glass",
                backdrop,
                backdrop_origin,
                &root_glass,
                |ui| {
                    ui.vertical(|ui| {
                        // 1) Top bar — liquid glass surface spanning full width.
                        let mut opened_settings = false;
                        self.topbar_optical(ui, ctx, theme, backdrop, backdrop_origin, &mut opened_settings);
                        if opened_settings {
                            self.show_settings = true;
                        }
                        ui.add_space(10.0);

                        // 2) Sidebar — vertical stack of nav buttons inside a glass box.
                        let narrow = ui.available_width() < 640.0;
                        self.sidebar_optical(ui, ctx, theme, backdrop, backdrop_origin, narrow);
                        ui.add_space(12.0);

                        // 3) Content — scrollable; dashboard shows ALL stats together.
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.content_optical(ui, ctx, theme, backdrop, backdrop_origin, snapshot, kill_sys);
                        });
                    });
                },
            );
        });

        let ctx = ui.ctx();

        // Settings as a separate floating egui viewport (native OS window).
        if self.show_settings {
            let settings_state = self.settings_state.clone();
            let viewport_close = ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("settings_window"),
                egui::ViewportBuilder::default()
                    .with_title("⚙️ Settings")
                    .with_inner_size([380.0, 340.0])
                    .with_min_inner_size([320.0, 260.0]),
                |view_ui, _class| {
                    let dark_mode = *settings_state.lock().unwrap();
                    GlisseTheme::set_on_ctx(
                        view_ui.ctx(),
                        if dark_mode {
                            GlisseTheme::DARK
                        } else {
                            GlisseTheme::LIGHT
                        },
                    );
                    if view_ui.ctx().input(|i| i.viewport().close_requested()) {
                        return true;
                    }
                    // Build backdrop for the settings window too.
                    let s_rect = view_ui.available_rect_before_wrap();
                    let s_backdrop = self.backdrop.get_or_create(
                        view_ui.ctx(),
                        s_rect.size(),
                        if dark_mode {
                            Color32::from_rgb(16, 18, 26)
                        } else {
                            Color32::from_rgb(242, 243, 247)
                        },
                    );
                    self.settings_window_optical(view_ui, ctx, theme, &s_backdrop, s_rect.min, &settings_state)
                },
            );
            close_settings = viewport_close;
        }

        close_settings
    }

    // ── Top bar: optical glass surface ──────────────────────────────
    fn topbar_optical(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        theme: &GlisseTheme,
        backdrop: &OpticalGlassBackdrop,
        backdrop_origin: Pos2,
        opened_settings: &mut bool,
    ) {
        let glass = Glass::new()
            .corner_radius(12.0)
            .padding(egui::Margin::same(10))
            .tint(if theme.dark {
                Color32::from_rgba_premultiplied(25, 25, 27, 150)
            } else {
                Color32::from_rgba_premultiplied(250, 251, 253, 160)
            });
        paint_optical_glass_box(
            ctx,
            ui,
            "topbar_glass",
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Glisse System Monitor")
                            .size(18.0)
                            .strong()
                            .color(theme.foreground),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new("Liquid Glass  •  egui  •  sysinfo")
                            .size(11.0)
                            .color(theme.muted),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(10.0);
                        if Button::new("⚙️")
                            .size(Size::Sm)
                            .variant(glisse::ButtonVariant::Glass)
                            .show(ui)
                            .clicked()
                        {
                            *opened_settings = true;
                        }
                    });
                });
            },
        );
    }

    // ── Sidebar: optical glass surface ──────────────────────────────
    fn sidebar_optical(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        theme: &GlisseTheme,
        backdrop: &OpticalGlassBackdrop,
        backdrop_origin: Pos2,
        narrow: bool,
    ) {
        let icon_mode = narrow;
        let glass = Glass::new()
            .variant(if narrow {
                GlassVariant::Clear
            } else {
                GlassVariant::Regular
            })
            .corner_radius(16.0)
            .padding(egui::Margin::same(14))
            .tint(if self.dark_mode() {
                Color32::from_rgba_premultiplied(20, 20, 22, 140)
            } else {
                Color32::from_rgba_premultiplied(245, 246, 248, 150)
            });
        paint_optical_glass_box(
            ctx,
            ui,
            "sidebar_glass",
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    Sidebar::group_label(ui, "MONITOR", icon_mode);
                    ui.add_space(8.0);

                    let mut nav_changed: Option<View> = None;

                    for view in [
                        View::Dashboard,
                        View::Cpu,
                        View::Memory,
                        View::Disk,
                        View::Network,
                        View::Processes,
                    ] {
                        let active = self.view == view;
                        if Sidebar::menu_button(
                            ui,
                            view.title(),
                            Some(view.icon()),
                            None,
                            active,
                            icon_mode,
                        )
                        .clicked()
                        {
                            nav_changed = Some(view);
                        }
                    }

                    ui.add_space(8.0);

                    if let Some(view) = nav_changed {
                        self.view = view;
                    }
                });
            },
        );
    }

    // ── Content: optical glass surface ──────────────────────────────
    fn content_optical(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        theme: &GlisseTheme,
        backdrop: &OpticalGlassBackdrop,
        backdrop_origin: Pos2,
        snapshot: &Snapshot,
        kill_sys: &mut System,
    ) {
        let glass = Glass::new()
            .variant(GlassVariant::Regular)
            .corner_radius(16.0)
            .padding(egui::Margin::same(14));
        paint_optical_glass_box(
            ctx,
            ui,
            "content_glass",
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.add_space(4.0);
                match self.view {
                    View::Dashboard => {
                        dashboard::show_optical(ui, ctx, theme, snapshot, &self.cpu_hist, &self.mem_hist, backdrop, backdrop_origin)
                    }
                    View::Cpu => cpu::show_optical(ui, ctx, theme, snapshot, &self.per_core_hist, backdrop, backdrop_origin),
                    View::Memory => memory::show_optical(ui, ctx, theme, snapshot, &self.mem_hist, backdrop, backdrop_origin),
                    View::Disk => disk::show_optical(ui, ctx, theme, snapshot, backdrop, backdrop_origin),
                    View::Network => network::show_optical(ui, ctx, theme, snapshot, backdrop, backdrop_origin),
                    View::Processes => processes::show_optical(ui, ctx, theme, snapshot, kill_sys, backdrop, backdrop_origin),
                    View::Settings => {
                        ui.label("Settings open in their own window (⚙️).");
                    }
                }
            },
        );
    }

    // ── Settings window: optical glass ──────────────────────────────
    fn settings_window_optical(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        theme: &GlisseTheme,
        backdrop: &OpticalGlassBackdrop,
        backdrop_origin: Pos2,
        settings_state: &Arc<Mutex<bool>>,
    ) -> bool {
        let mut close_requested = false;
        let glass = Glass::new()
            .variant(GlassVariant::Regular)
            .corner_radius(20.0)
            .padding(egui::Margin::same(18));
        paint_optical_glass_box(
            ctx,
            ui,
            "settings_glass",
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Appearance")
                            .size(14.0)
                            .strong()
                            .color(theme.foreground),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Dark mode").color(theme.foreground));
                        ui.add_space(14.0);
                        let mut on = *settings_state.lock().unwrap();
                        if Switch::new(&mut on).show(ui).changed() {
                            *settings_state.lock().unwrap() = on;
                        }
                    });
                    ui.add_space(24.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Glisse System Monitor v0.1.0")
                            .size(12.0)
                            .color(theme.muted),
                    );
                    ui.label(
                        RichText::new("Built with glisse (Liquid Glass for egui) + eframe + sysinfo")
                            .size(10.0)
                            .color(theme.muted),
                    );
                    ui.add_space(18.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Button::new("Close")
                            .size(Size::Sm)
                            .variant(glisse::ButtonVariant::Glass)
                            .show(ui)
                            .clicked()
                        {
                            close_requested = true;
                        }
                    });
                });
            },
        );
        close_requested
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::new(Arc::new(Mutex::new(true)))
    }
}

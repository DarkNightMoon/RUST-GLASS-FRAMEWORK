use crate::ui::widgets::{gauge, sparkline};
use crate::ui::widgets::optical_glass::{paint_optical_glass_box, OpticalGlassBackdrop};
use egui::{Color32, Pos2, RichText, Sense, Ui, Vec2};
use glisse::{Glass, GlisseTheme, GlassVariant};

pub fn show_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    snapshot: &crate::metrics::snapshot::Snapshot,
    per_core_hist: &[Vec<f32>],
    backdrop: &OpticalGlassBackdrop,
    backdrop_origin: Pos2,
) {
    ui.heading(
        RichText::new("CPU")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    // Large total-CPU gauge inside a Liquid Glass panel.
    {
        let glass = Glass::new()
            .variant(GlassVariant::Regular)
            .corner_radius(16.0)
            .padding(egui::Margin::same(12));
        paint_optical_glass_box(
            ctx,
            ui,
            "cpu_gauge_glass",
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.vertical_centered(|ui| {
                    let size = (ui.available_width().min(ui.available_height()) * 0.45).clamp(180.0, 340.0);
                    let rect = ui
                        .allocate_exact_size(Vec2::splat(size), Sense::hover())
                        .0;
                    gauge::Gauge::show(
                        ui,
                        theme,
                        rect,
                        snapshot.cpu_total_percent / 100.0,
                        &format!("{:.1}%", snapshot.cpu_total_percent),
                    );
                });
            },
        );
    }

    ui.add_space(14.0);
    ui.label(
        RichText::new("Per-core usage")
            .size(12.0)
            .strong()
            .color(theme.muted),
    );
    ui.add_space(8.0);

    // Each core row inside a small glass panel.
    for (i, (core_pct, hist)) in snapshot
        .cpu_per_core
        .iter()
        .zip(per_core_hist)
        .enumerate()
    {
        let glass = Glass::new()
            .corner_radius(10.0)
            .padding(egui::Margin::same(10))
            .tint(if theme.dark {
                Color32::from_rgba_premultiplied(30, 30, 32, 120)
            } else {
                Color32::from_rgba_premultiplied(248, 249, 251, 140)
            });
        paint_optical_glass_box(
            ctx,
            ui,
            format!("core_{}_glass", i),
            backdrop,
            backdrop_origin,
            &glass,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Core {}", i))
                            .size(10.0)
                            .color(theme.muted),
                    );
                    ui.label(
                        RichText::new(format!("{:.0}%", core_pct))
                            .size(14.0)
                            .strong()
                            .color(theme.foreground),
                    );
                    let rect = ui
                        .allocate_exact_size(Vec2::new(140.0, 22.0), Sense::hover())
                        .0;
                    sparkline::show(ui, rect, hist, theme.fill);
                });
            },
        );
        ui.add_space(6.0);
    }
}

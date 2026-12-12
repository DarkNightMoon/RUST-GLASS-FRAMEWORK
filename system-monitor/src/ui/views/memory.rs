use crate::metrics::snapshot::Snapshot;
use egui::{Color32, Pos2, RichText, Ui};
use glisse::{glass_box, Glass, GlisseTheme, GlassVariant};
use crate::ui::widgets::optical_glass::paint_optical_glass_box;

pub fn show_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    snapshot: &Snapshot,
    mem_hist: &[f32],
    backdrop: &glisse::optics::GlassBackdrop,
    backdrop_origin: Pos2,
) {
    ui.heading(
        RichText::new("Memory")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    let used_gb = snapshot.memory_used as f64 / 1_024.0 / 1_024.0 / 1_024.0;
    let total_gb = if snapshot.memory_total > 0 {
        snapshot.memory_total as f64 / 1_024.0 / 1_024.0 / 1_024.0
    } else {
        0.0
    };

    metric_card_optical(
        ui,
        ctx,
        theme,
        "card_memory_used",
        backdrop,
        backdrop_origin,
        "MEMORY USED",
        &format!(
            "{:.1}%  ({:.1} GB / {:.1} GB)",
            snapshot.memory_percent, used_gb, total_gb
        ),
        snapshot.memory_percent / 100.0,
        Some(mem_hist),
    );

    ui.add_space(10.0);

    if snapshot.swap_total > 0 {
        let swap_used_gb = snapshot.swap_used as f64 / 1_024.0 / 1_024.0 / 1_024.0;
        let swap_total_gb = snapshot.swap_total as f64 / 1_024.0 / 1_024.0 / 1_024.0;
        let swap_frac = snapshot.swap_used as f32 / snapshot.swap_total as f32;
        metric_card_optical(
            ui,
            ctx,
            theme,
            "card_swap_used",
            backdrop,
            backdrop_origin,
            "SWAP USED",
            &format!(
                "{:.1}%  ({:.1} GB / {:.1} GB)",
                swap_frac * 100.0, swap_used_gb, swap_total_gb
            ),
            swap_frac,
            None,
        );
    } else {
        metric_card_optical(
            ui,
            ctx,
            theme,
            "card_swap",
            backdrop,
            backdrop_origin,
            "SWAP",
            "Not available",
            0.0,
            None,
        );
    }
}

fn metric_card_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    card_id: &str,
    backdrop: &glisse::optics::GlassBackdrop,
    backdrop_origin: Pos2,
    label: &str,
    value: &str,
    fraction: f32,
    history: Option<&[f32]>,
) {
    let fraction = fraction.clamp(0.0, 1.0);

    let glass = Glass::new()
        .corner_radius(14.0)
        .padding(egui::Margin::same(14))
        .tint(if theme.dark {
            Color32::from_rgba_premultiplied(30, 30, 32, 130)
        } else {
            Color32::from_rgba_premultiplied(248, 249, 251, 150)
        });

    crate::ui::widgets::optical_glass::paint_optical_glass_box(
        ctx,
        ui,
        card_id,
        backdrop,
        backdrop_origin,
        &glass,
        |ui| {
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(label)
                        .size(10.0)
                        .color(theme.muted),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(value)
                        .size(22.0)
                        .strong()
                        .color(theme.foreground),
                );
                ui.add_space(8.0);
                glisse::Progress::determinate(fraction, 1.0)
                    .width(ui.available_width())
                    .show(ui);
                if let Some(hist) = history {
                    if hist.len() >= 2 {
                        ui.add_space(6.0);
                        let rect = ui
                            .allocate_exact_size(Vec2::new(ui.available_width(), 20.0), egui::Sense::hover())
                            .0;
                        crate::ui::widgets::sparkline::show(ui, rect, hist, theme.fill);
                    }
                }
            });
        },
    );
}

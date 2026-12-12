use crate::metrics::snapshot::Snapshot;
use egui::{Color32, Pos2, RichText, Ui};
use glisse::{glass_box, Glass, GlisseTheme, GlassVariant};
use crate::ui::widgets::optical_glass::paint_optical_glass_box;

pub fn show_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    snapshot: &Snapshot,
    backdrop: &glisse::optics::GlassBackdrop,
    backdrop_origin: Pos2,
) {
    ui.heading(
        RichText::new("Network")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    if snapshot.networks.is_empty() {
        ui.label(
            RichText::new("No network interfaces detected").color(theme.muted),
        );
        return;
    }

    for (i, n) in snapshot.networks.iter().enumerate() {
        metric_card_optical(
            ui,
            ctx,
            theme,
            &format!("card_network_{}", i),
            backdrop,
            backdrop_origin,
            &n.name,
            &format!(
                "↓ {} /s   ↑ {} /s   (total: ↓ {} / ↑ {})",
                crate::metrics::snapshot::format_bytes(n.rx_bytes_per_sec),
                crate::metrics::snapshot::format_bytes(n.tx_bytes_per_sec),
                crate::metrics::snapshot::format_bytes(n.total_rx),
                crate::metrics::snapshot::format_bytes(n.total_tx),
            ),
            0.0,
            None,
        );
        ui.add_space(10.0);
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
    _fraction: f32,
    _history: Option<&[f32]>,
) {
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
            });
        },
    );
}

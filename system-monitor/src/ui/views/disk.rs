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
        RichText::new("Disk")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    if snapshot.disks.is_empty() {
        ui.label(
            RichText::new("No disks detected").color(theme.muted),
        );
        return;
    }

    for (i, d) in snapshot.disks.iter().enumerate() {
        let used_gb = d.used_bytes as f64 / 1_024.0 / 1_024.0 / 1_024.0;
        let total_gb = d.total_bytes as f64 / 1_024.0 / 1_024.0 / 1_024.0;
        let name = if d.name.is_empty() {
            d.mount_point.as_str()
        } else {
            d.name.as_str()
        };
        metric_card_optical(
            ui,
            ctx,
            theme,
            &format!("card_disk_{}", i),
            backdrop,
            backdrop_origin,
            name,
            &format!(
                "{:.1}%  ({:.1} GB / {:.1} GB)  [{}]",
                d.percent, used_gb, total_gb, d.disk_type
            ),
            d.percent / 100.0,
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
    fraction: f32,
    _history: Option<&[f32]>,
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
            });
        },
    );
}

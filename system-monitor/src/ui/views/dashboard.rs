use crate::metrics::snapshot::Snapshot;
use crate::ui::views::View;
use crate::ui::widgets::optical_glass::OpticalGlassBackdrop;
use egui::{Color32, Pos2, RichText, Ui, Vec2};
use glisse::{Glass, GlisseTheme, GlassVariant};

pub fn show_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    snapshot: &Snapshot,
    cpu_hist: &[f32],
    mem_hist: &[f32],
    backdrop: &OpticalGlassBackdrop,
    backdrop_origin: Pos2,
) {
    ui.heading(
        RichText::new("Dashboard")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    // Cards flow horizontally and wrap to the next line when they don't fit.
    // All cards are Liquid Glass panels with rim lighting.
    ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
    ui.horizontal_wrapped(|ui| {
        let cpu_frac = snapshot.cpu_total_percent / 100.0;
        metric_card_optical(
            ui,
            ctx,
            theme,
            "card_cpu",
            backdrop,
            backdrop_origin,
            "CPU",
            &format!("{:.1}%", snapshot.cpu_total_percent),
            cpu_frac,
            Some(cpu_hist),
        );

        let mem_frac = snapshot.memory_percent / 100.0;
        metric_card_optical(
            ui,
            ctx,
            theme,
            "card_memory",
            backdrop,
            backdrop_origin,
            "MEMORY",
            &format!("{:.1}%", snapshot.memory_percent),
            mem_frac,
            Some(mem_hist),
        );

        let swap_frac = if snapshot.swap_total > 0 {
            snapshot.swap_used as f32 / snapshot.swap_total as f32
        } else {
            0.0
        };
        metric_card_optical(
            ui,
            ctx,
            theme,
            "card_swap",
            backdrop,
            backdrop_origin,
            "SWAP",
            &format!("{:.1}%", swap_frac * 100.0),
            swap_frac,
            None,
        );

        for (i, d) in snapshot.disks.iter().enumerate() {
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
                &format!("{:.1}%", d.percent),
                d.percent / 100.0,
                None,
            );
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
                    "↓ {} /s   ↑ {} /s",
                    crate::metrics::snapshot::format_bytes(n.rx_bytes_per_sec),
                    crate::metrics::snapshot::format_bytes(n.tx_bytes_per_sec)
                ),
                0.0,
                None,
            );
        }

        if let Some(pct) = snapshot.battery_percent {
            let label = if snapshot.battery_charging.unwrap_or(false) {
                "Battery (charging)"
            } else {
                "Battery"
            };
            metric_card_optical(
                ui,
                ctx,
                theme,
                "card_battery",
                backdrop,
                backdrop_origin,
                label,
                &format!("{:.0}%", pct),
                pct / 100.0,
                None,
            );
        }
        if let Some(u) = snapshot.uptime {
            metric_card_optical(
                ui,
                ctx,
                theme,
                "card_uptime",
                backdrop,
                backdrop_origin,
                "Uptime",
                &format_uptime(u.as_secs()),
                0.0,
                None,
            );
        }
    });
}

fn metric_card_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    card_id: &str,
    backdrop: &OpticalGlassBackdrop,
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

fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

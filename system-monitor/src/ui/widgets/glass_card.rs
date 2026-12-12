use crate::ui::widgets::sparkline;
use egui::{Color32, Ui, Vec2};
use glisse::{
    glass_box, Glass, GlisseTheme, GlassVariant,
};

/// A Liquid Glass surface container. Wraps any content in a frosted glass
/// panel with shadow, rim shine, and hover/active states.
///
/// Uses a stable ID so `glass_box` can cache the rect between frames
/// and actually paint the glass (Glass::show() uses next_auto_id() which
/// changes every frame, preventing the glass from ever being painted).
pub fn show<R>(
    ui: &mut Ui,
    id_source: impl std::hash::Hash + std::fmt::Debug,
    theme: &GlisseTheme,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let glass = Glass::new()
        .variant(GlassVariant::Regular)
        .corner_radius(16.0)
        .padding(egui::Margin::same(12))
        .tint(if theme.dark {
            Color32::from_rgba_premultiplied(20, 20, 22, 140)
        } else {
            Color32::from_rgba_premultiplied(245, 246, 248, 150)
        });
    glass_box(ui, id_source, &glass, add_contents)
}

/// Top bar glass surface spanning full width.
pub fn topbar_glass<R>(
    ui: &mut Ui,
    theme: &GlisseTheme,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let glass = Glass::new()
        .corner_radius(12.0)
        .padding(egui::Margin::same(10))
        .tint(if theme.dark {
            Color32::from_rgba_premultiplied(25, 25, 27, 160)
        } else {
            Color32::from_rgba_premultiplied(250, 251, 253, 170)
        });
    glass_box(ui, "topbar_glass", &glass, add_contents)
}

/// A metric card rendered as a Liquid Glass panel: label, big value, progress bar,
/// optional sparkline history, all inside frosted glass with rim lighting.
pub fn metric_card(
    ui: &mut Ui,
    theme: &GlisseTheme,
    card_id: &str,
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

    glass_box(ui, card_id, &glass, |ui| {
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
                    sparkline::show(ui, rect, hist, theme.fill);
                }
            }
        });
    });
}

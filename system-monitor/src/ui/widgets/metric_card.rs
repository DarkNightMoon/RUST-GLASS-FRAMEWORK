use egui::{RichText, Ui, Vec2};
use glisse::{Glass, GlisseTheme, Progress};

/// A Liquid Glass metric card: label, large value, a linear progress bar, and an
/// optional mini sparkline of recent history.
pub fn show(
    ui: &mut Ui,
    theme: &GlisseTheme,
    label: &str,
    value: &str,
    fraction: f32, // 0.0..=1.0 mapped to the progress bar
    history: Option<&[f32]>,
) {
    let fraction = fraction.clamp(0.0, 1.0);

    Glass::new().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.add_space(2.0);
            ui.label(RichText::new(label).size(10.5).color(theme.muted));
            ui.add_space(2.0);
            ui.label(RichText::new(value).size(24.0).strong().color(theme.foreground));
            ui.add_space(6.0);
            Progress::determinate(fraction, 1.0)
                .width(ui.available_width())
                .show(ui);
            if let Some(hist) = history {
                if hist.len() >= 2 {
                    ui.add_space(4.0);
                    let rect = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 24.0), egui::Sense::hover())
                        .0;
                    crate::ui::widgets::sparkline::show(ui, rect, hist, theme.fill);
                }
            }
        });
    });
}

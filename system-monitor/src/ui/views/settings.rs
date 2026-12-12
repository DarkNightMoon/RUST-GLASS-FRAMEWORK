use egui::{RichText, Ui};
use glisse::{Glass, GlisseTheme, Switch};

pub fn show(ui: &mut Ui, theme: &GlisseTheme, dark_mode: &mut bool) {
    ui.heading(RichText::new("Settings").color(theme.foreground));
    ui.add_space(12.0);

    Glass::new().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Appearance").size(12.0).strong().color(theme.foreground));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Dark mode").color(theme.foreground));
                ui.add_space(12.0);
                let mut on = *dark_mode;
                if Switch::new(&mut on).show(ui).changed() {
                    *dark_mode = on;
                }
            });
            ui.add_space(14.0);

            ui.label(RichText::new("Theme variant").size(12.0).strong().color(theme.foreground));
            ui.add_space(6.0);
            ui.label(
                RichText::new("Regular / Clear glass variants are selected per component in glisse.")
                    .size(11.0)
                    .color(theme.muted),
            );
        });
    });

    ui.add_space(16.0);
    Glass::new().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("About").size(12.0).strong().color(theme.foreground));
            ui.add_space(6.0);
            ui.label(RichText::new("Glisse System Monitor v0.1.0").color(theme.foreground));
            ui.label(RichText::new("Built with glisse (Liquid Glass for egui) + eframe + sysinfo").size(11.0).color(theme.muted));
            ui.label(RichText::new("100% Rust, native desktop, no webview.").size(11.0).color(theme.muted));
        });
    });
}

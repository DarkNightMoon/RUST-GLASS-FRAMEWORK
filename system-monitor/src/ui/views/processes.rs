use crate::metrics::snapshot::Snapshot;
use egui::{Color32, Pos2, RichText, Ui};
use glisse::{glass_box, Glass, GlisseTheme, GlassVariant};
use sysinfo::{Pid, System};
use crate::ui::widgets::optical_glass::paint_optical_glass_box;

pub fn show_optical(
    ui: &mut Ui,
    ctx: &egui::Context,
    theme: &GlisseTheme,
    snapshot: &Snapshot,
    sys: &mut System,
    backdrop: &glisse::optics::GlassBackdrop,
    backdrop_origin: Pos2,
) {
    ui.heading(
        RichText::new("Processes")
            .size(18.0)
            .strong()
            .color(theme.foreground),
    );
    ui.add_space(12.0);

    let glass = Glass::new()
        .variant(GlassVariant::Regular)
        .corner_radius(16.0)
        .padding(egui::Margin::same(12));
    paint_optical_glass_box(
        ctx,
        ui,
        "processes_glass",
        backdrop,
        backdrop_origin,
        &glass,
        |ui| {
            ui.vertical(|ui| {
                // Header row.
                ui.horizontal(|ui| {
                    ui.label(RichText::new("PID").strong().color(theme.muted));
                    ui.label(RichText::new("Name").strong().color(theme.muted));
                    ui.label(RichText::new("CPU %").strong().color(theme.muted));
                    ui.label(RichText::new("Memory").strong().color(theme.muted));
                    ui.label(RichText::new("Status").strong().color(theme.muted));
                    ui.label(RichText::new("").strong().color(theme.muted));
                });
                ui.add_space(6.0);

                for p in &snapshot.processes {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(p.pid.to_string()).color(theme.foreground));
                        ui.label(RichText::new(&p.name).color(theme.foreground));
                        ui.label(
                            RichText::new(format!("{:.1}", p.cpu_percent))
                                .color(theme.foreground),
                        );
                        ui.label(
                            RichText::new(crate::metrics::snapshot::format_bytes(p.memory_bytes))
                                .color(theme.foreground),
                        );
                        ui.label(RichText::new(&p.status).color(theme.muted));
                        if ui
                            .button(
                                RichText::new("Kill")
                                    .size(10.0)
                                    .color(theme.destructive),
                            )
                            .clicked()
                        {
                            let pid = Pid::from_u32(p.pid as u32);
                            if let Some(proc) = sys.process(pid) {
                                proc.kill();
                            }
                        }
                    });
                    ui.add_space(4.0);
                }

                if snapshot.processes.is_empty() {
                    ui.label(
                        RichText::new("No processes listed").color(theme.muted),
                    );
                }

                ui.add_space(8.0);
                ui.label(
                    RichText::new("Tip: the engine re-samples process metrics every ~1.5s.")
                        .size(10.0)
                        .color(theme.muted),
                );
            });
        },
    );
}

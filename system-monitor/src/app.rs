use crate::metrics::snapshot::Snapshot;
use crate::ui::shell::Shell;
use eframe::egui;
use glisse::GlisseTheme;
use std::sync::{Arc, Mutex, RwLock};
use sysinfo::System;

pub struct SystemMonitorApp {
    /// Latest metrics snapshot, continuously refreshed by the background engine.
    snapshot: Arc<RwLock<Snapshot>>,
    /// A dedicated sysinfo handle used only for on-demand actions (e.g. Kill process)
    /// so the UI thread never blocks on the engine's refresh cycle.
    kill_sys: System,
    shell: Shell,
}

impl SystemMonitorApp {
    pub fn new(snapshot: Arc<RwLock<Snapshot>>) -> Self {
        let settings_state = Arc::new(Mutex::new(true)); // dark_mode = true by default
        Self {
            snapshot,
            kill_sys: System::new_all(),
            shell: Shell::new(settings_state),
        }
    }
}

impl eframe::App for SystemMonitorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Install the glisse theme (dark/light) on the egui context each frame.
        let dark_mode = *self.shell.settings_state.lock().unwrap();
        GlisseTheme::set_on_ctx(
            ui.ctx(),
            if dark_mode {
                GlisseTheme::DARK
            } else {
                GlisseTheme::LIGHT
            },
        );
        let theme = GlisseTheme::from_ctx(ui.ctx());

        // Grab a clone of the latest owned snapshot (no sysinfo calls on UI thread).
        let snapshot = self.snapshot.read().expect("metrics snapshot lock").clone();

        let ctx = ui.ctx();
        let close_settings = self.shell.show(ctx, ui, &theme, &snapshot, &mut self.kill_sys);

        if close_settings {
            self.shell.show_settings = false;
        }

        // Keep the UI ticking so metrics refresh and sidebar springs stay smooth.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(1500));
    }
}

mod app;
mod metrics;
mod ui;

use app::SystemMonitorApp;
use eframe::egui;
use metrics::engine::MetricsEngine;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 840.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("Glisse System Monitor")
            .with_resizable(true),
        ..Default::default()
    };

    // Start the metrics engine on a background thread. It owns sysinfo and produces
    // an owned Snapshot every ~1.5s, exposed through `snapshot`.
    let (snapshot, _engine_handle) = MetricsEngine::spawn();
    // `_engine_handle` is intentionally dropped: std::thread::JoinHandle detaches on drop,
    // so the metrics thread keeps running for the lifetime of the process.

    eframe::run_native(
        "System Monitor",
        options,
        Box::new(|_cc| Ok(Box::new(SystemMonitorApp::new(snapshot)))),
    )
}

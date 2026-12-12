use std::time::{Duration, Instant};

/// A point-in-time, fully-owned snapshot of system metrics.
///
/// All types here are `Clone` + `Send + Sync` so the UI thread can grab a cheap
/// clone each frame without holding any sysinfo handle.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub timestamp: Instant,
    pub cpu_total_percent: f32,
    pub cpu_per_core: Vec<f32>,
    pub memory_used: u64,
    pub memory_total: u64,
    pub memory_percent: f32,
    pub swap_used: u64,
    pub swap_total: u64,
    pub disks: Vec<DiskSnapshot>,
    pub networks: Vec<NetworkSnapshot>,
    pub processes: Vec<ProcessSnapshot>,
    pub battery_percent: Option<f32>,
    pub battery_charging: Option<bool>,
    pub uptime: Option<Duration>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskSnapshot {
    pub name: String,
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub percent: f32,
    pub disk_type: String,
    pub read_bytes_per_sec: u64,
    pub written_bytes_per_sec: u64,
}

#[derive(Debug, Clone, Default)]
pub struct NetworkSnapshot {
    pub name: String,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
    pub total_rx: u64,
    pub total_tx: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ProcessSnapshot {
    pub pid: i32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub memory_percent: f32,
    pub status: String,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            timestamp: Instant::now(),
            cpu_total_percent: 0.0,
            cpu_per_core: Vec::new(),
            memory_used: 0,
            memory_total: 0,
            memory_percent: 0.0,
            swap_used: 0,
            swap_total: 0,
            disks: Vec::new(),
            networks: Vec::new(),
            processes: Vec::new(),
            battery_percent: None,
            battery_charging: None,
            uptime: None,
        }
    }
}

/// Human readable byte count (KB / MB / GB / TB).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_owned();
    }
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[idx])
    } else {
        format!("{:.1} {}", size, UNITS[idx])
    }
}

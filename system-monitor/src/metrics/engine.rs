use crate::metrics::snapshot::{DiskSnapshot, NetworkSnapshot, ProcessSnapshot, Snapshot};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

const REFRESH_INTERVAL_MS: u64 = 1500;

pub struct MetricsEngine {
    sys: System,
    disks: Disks,
    networks: Networks,
    snapshot: Arc<RwLock<Snapshot>>,
    prev_disk: HashMap<String, (u64, u64, Instant)>,
    prev_net: HashMap<String, (u64, u64, Instant)>,
}

impl MetricsEngine {
    pub fn spawn() -> (Arc<RwLock<Snapshot>>, thread::JoinHandle<()>) {
        let sys = System::new_all();
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        let snapshot = Arc::new(RwLock::new(Snapshot::default()));
        let snap_clone = Arc::clone(&snapshot);

        let handle = thread::spawn(move || {
            let engine = Self {
                sys,
                disks,
                networks,
                snapshot,
                prev_disk: HashMap::new(),
                prev_net: HashMap::new(),
            };
            engine.run();
        });

        (snap_clone, handle)
    }

    fn run(mut self) {
        let interval = Duration::from_millis(REFRESH_INTERVAL_MS);
        loop {
            let tick = Instant::now();

            self.sys.refresh_cpu_all();
            self.sys.refresh_memory();
            self.disks.refresh(false);
            self.networks.refresh(false);
            // `true` removes dead processes from the tracked set.
            self.sys.refresh_processes(ProcessesToUpdate::All, true);

            let now = Instant::now();
            let snap = build_snapshot(
                &self.sys,
                &self.disks,
                &self.networks,
                now,
                &mut self.prev_disk,
                &mut self.prev_net,
            );
            if let Ok(mut guard) = self.snapshot.write() {
                *guard = snap;
            }

            let elapsed = tick.elapsed();
            if elapsed < interval {
                thread::sleep(interval - elapsed);
            }
        }
    }
}

fn build_snapshot(
    sys: &System,
    disks: &Disks,
    networks: &Networks,
    now: Instant,
    prev_disk: &mut HashMap<String, (u64, u64, Instant)>,
    prev_net: &mut HashMap<String, (u64, u64, Instant)>,
) -> Snapshot {
    let cpu_total = sys.global_cpu_usage();
    let cpu_per_core: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage()).collect();

    let mem_total = sys.total_memory();
    let mem_used = sys.used_memory();
    let mem_percent = if mem_total > 0 {
        mem_used as f32 / mem_total as f32 * 100.0
    } else {
        0.0
    };
    let swap_used = sys.used_swap();
    let swap_total = sys.total_swap();

    // --- disks ---
    let mut disks_out = Vec::new();
    for disk in disks.list() {
        let key = disk.name().to_string_lossy().to_string();
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        let percent = if total > 0 {
            used as f32 / total as f32 * 100.0
        } else {
            0.0
        };

        let usage = disk.usage();
        let (rps, wps) = if let Some(&(pr, pw, pt)) = prev_disk.get(&key) {
            let dt = now.duration_since(pt).as_secs_f64().max(0.001);
            let tr = usage.total_read_bytes.saturating_sub(pr);
            let tw = usage.total_written_bytes.saturating_sub(pw);
            ((tr as f64 / dt) as u64, (tw as f64 / dt) as u64)
        } else {
            (0, 0)
        };
        prev_disk.insert(key, (usage.total_read_bytes, usage.total_written_bytes, now));

        disks_out.push(DiskSnapshot {
            name: disk.name().to_string_lossy().to_string(),
            mount_point: disk.mount_point().to_string_lossy().to_string(),
            total_bytes: total,
            available_bytes: available,
            used_bytes: used,
            percent,
            disk_type: format!("{:?}", disk.kind()),
            read_bytes_per_sec: rps,
            written_bytes_per_sec: wps,
        });
    }

    // --- networks ---
    let mut networks_out = Vec::new();
    for (name, net) in networks.list() {
        let total_rx = net.total_received();
        let total_tx = net.total_transmitted();
        let (rxps, txps) = if let Some(&(pr, pw, pt)) = prev_net.get(name) {
            let dt = now.duration_since(pt).as_secs_f64().max(0.001);
            let tr = total_rx.saturating_sub(pr);
            let tw = total_tx.saturating_sub(pw);
            ((tr as f64 / dt) as u64, (tw as f64 / dt) as u64)
        } else {
            (0, 0)
        };
        prev_net.insert(name.clone(), (total_rx, total_tx, now));

        networks_out.push(NetworkSnapshot {
            name: name.clone(),
            rx_bytes_per_sec: rxps,
            tx_bytes_per_sec: txps,
            total_rx,
            total_tx,
        });
    }

    // --- processes (top 60 by CPU) ---
    let mut processes: Vec<ProcessSnapshot> = sys
        .processes()
        .values()
        .map(|p| ProcessSnapshot {
            pid: p.pid().as_u32() as i32,
            name: p.name().to_string_lossy().to_string(),
            cpu_percent: p.cpu_usage(),
            memory_bytes: p.memory(),
            memory_percent: if mem_total > 0 {
                p.memory() as f32 / mem_total as f32 * 100.0
            } else {
                0.0
            },
            status: format!("{:?}", p.status()),
        })
        .collect();
    processes.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    processes.truncate(60);

    // sysinfo 0.34 has no battery support.
    let uptime = (System::uptime() > 0).then(|| Duration::from_secs(System::uptime()));

    Snapshot {
        timestamp: now,
        cpu_total_percent: cpu_total,
        cpu_per_core,
        memory_used: mem_used,
        memory_total: mem_total,
        memory_percent: mem_percent,
        swap_used,
        swap_total,
        disks: disks_out,
        networks: networks_out,
        processes,
        battery_percent: None,
        battery_charging: None,
        uptime,
    }
}

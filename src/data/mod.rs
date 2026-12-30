mod history;
mod system;

use crate::model::{History, Snapshot};
use crate::win;
use std::collections::HashSet;
use std::time::Instant;
use sysinfo::{
    CpuRefreshKind, DiskRefreshKind, Disks, Gpus, MemoryRefreshKind, Networks, RefreshKind, System,
};

pub struct Sampler {
    pub snap: Snapshot,
    pub hist: History,
    pub efficiency: HashSet<u32>,
    sys: System,
    disks: Option<Disks>,
    networks: Option<Networks>,
    gpus: Option<Gpus>,
    last: Option<Instant>,
    cpu_base_mhz: u64,
    disk_perf: Option<win::DiskPerf>,
}

impl Sampler {
    pub fn new() -> Self {
        let kind = RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything())
            ;
        let sys = match System::new_with_specifics(kind) {
            Ok(s) => s,
            Err(_) => System::new_with_specifics(RefreshKind::nothing()).unwrap_or_else(|_| unreachable!()),
        };
        let mut sampler = Self {
            snap: Snapshot::default(),
            hist: History::default(),
            efficiency: HashSet::new(),
            sys,
            disks: Disks::new_with_refreshed_list().ok(),
            networks: Networks::new_with_refreshed_list().ok(),
            gpus: Gpus::new_with_refreshed_list().ok(),
            last: None,
            cpu_base_mhz: win::cpu_base_mhz(),
            disk_perf: win::DiskPerf::new(),
        };
        sampler.refresh();
        sampler
    }

    pub fn refresh(&mut self) {
        let t0 = Instant::now();
        let dt = self.last.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
        self.last = Some(t0);
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };

        self.sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        self.sys.refresh_memory_specifics(MemoryRefreshKind::everything());
        if let Some(d) = self.disks.as_mut() {
            d.refresh_specifics(true, DiskRefreshKind::everything());
        }
        if let Some(n) = self.networks.as_mut() {
            n.refresh(true);
        }
        if let Some(g) = self.gpus.as_mut() {
            g.refresh(true);
        }

        let mut snap = Snapshot::default();
        let cpus = self.sys.cpus();
        let total = self.sys.global_cpu_usage();
        snap.cpu_total = if total.is_finite() { total.clamp(0.0, 100.0) } else { 0.0 };
        snap.cpu_cores = cpus
            .iter()
            .map(|c| {
                let u = c.usage();
                if u.is_finite() {
                    u.clamp(0.0, 100.0)
                } else {
                    0.0
                }
            })
            .collect();
        snap.cpu_brand = cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default();
        snap.cpu_freq_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);
        snap.cores_logical = cpus.len().max(1);
        snap.cores_physical = System::physical_core_count().unwrap_or(snap.cores_logical).max(1);
        snap.cpu_base_mhz = if self.cpu_base_mhz > 0 { self.cpu_base_mhz } else { snap.cpu_freq_mhz };

        snap.mem_total = self.sys.total_memory();
        snap.mem_used = self.sys.used_memory();
        snap.mem_avail = self.sys.available_memory();
        snap.swap_total = self.sys.total_swap();
        snap.swap_used = self.sys.used_swap();
        snap.perf = win::perf_info();
        snap.uptime = System::uptime().unwrap_or(0);
        snap.is_admin = win::is_admin();

        snap.disks = system::read_disks(self.disks.as_ref(), dt);
        if let Some(perf) = self.disk_perf.as_mut() {
            let map = perf.collect();
            if !map.is_empty() {
                system::apply_disk_perf(&mut snap.disks, &map);
            }
        }
        snap.nets = system::read_nets(self.networks.as_ref(), dt);
        snap.gpus = system::read_gpus(self.gpus.as_ref());

        snap.total_threads = snap.perf.threads;
        snap.total_handles = snap.perf.handles;
        snap.sample_ms = t0.elapsed().as_millis() as u64;

        history::push_sample(&mut self.hist, &snap);
        self.snap = snap;
    }
}

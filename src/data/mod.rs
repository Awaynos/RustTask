use crate::model::{History, Snapshot};
use crate::win;
use std::collections::HashSet;
use std::time::Instant;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

pub struct Sampler {
    pub snap: Snapshot,
    pub hist: History,
    pub efficiency: HashSet<u32>,
    sys: System,
    last: Option<Instant>,
    cpu_base_mhz: u64,
}

impl Sampler {
    pub fn new() -> Self {
        let kind = RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything());
        let sys = System::new_with_specifics(kind)
            .unwrap_or_else(|_| System::new_with_specifics(RefreshKind::nothing()).unwrap_or_else(|_| unreachable!()));
        let mut sampler = Self {
            snap: Snapshot::default(),
            hist: History::default(),
            efficiency: HashSet::new(),
            sys,
            last: None,
            cpu_base_mhz: win::cpu_base_mhz(),
        };
        sampler.refresh();
        sampler
    }

    pub fn refresh(&mut self) {
        let t0 = Instant::now();
        self.last = Some(t0);
        self.sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        self.sys.refresh_memory_specifics(MemoryRefreshKind::everything());
        let mut snap = Snapshot::default();
        let cpus = self.sys.cpus();
        let total = self.sys.global_cpu_usage();
        snap.cpu_total = if total.is_finite() { total.clamp(0.0, 100.0) } else { 0.0 };
        snap.cpu_cores = cpus
            .iter()
            .map(|c| {
                let u = c.usage();
                if u.is_finite() { u.clamp(0.0, 100.0) } else { 0.0 }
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
        snap.total_threads = snap.perf.threads;
        snap.total_handles = snap.perf.handles;
        snap.sample_ms = t0.elapsed().as_millis() as u64;
        self.snap = snap;
    }
}

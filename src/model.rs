#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GroupKind {
    Apps,
    Background,
    Windows,
}

impl Default for GroupKind {
    fn default() -> Self {
        GroupKind::Background
    }
}

impl GroupKind {
    pub const ALL: [GroupKind; 3] = [GroupKind::Apps, GroupKind::Background, GroupKind::Windows];

    pub fn index(self) -> usize {
        match self {
            GroupKind::Apps => 0,
            GroupKind::Background => 1,
            GroupKind::Windows => 2,
        }
    }

    pub fn title_ru(self) -> &'static str {
        match self {
            GroupKind::Apps => "Приложения",
            GroupKind::Background => "Фоновые процессы",
            GroupKind::Windows => "Системные процессы",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WindowInfo {
    pub title: String,
    pub hung: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FileMeta {
    pub description: String,
    pub company: String,
}

#[derive(Clone, Debug, Default)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub display: String,
    pub publisher: String,
    pub exe: Option<String>,
    pub cmd: String,
    pub memory: u64,
    pub cpu: f32,
    pub gpu: Option<f32>,
    pub gpu_mem: Option<u64>,
    pub disk_r: u64,
    pub disk_w: u64,
    pub user: String,
    pub session_id: u32,
    pub cpu_time_ms: u64,
    pub run_time: u64,
    pub start_time: u64,
    pub parent_pid: Option<u32>,
    pub is_app: bool,
    pub hung: bool,
    pub window_title: Option<String>,
    pub category: GroupKind,
    pub app_key: Option<String>,
    pub efficiency: bool,
    pub service_hint: Option<String>,
    pub protected: bool,
}

impl ProcInfo {
    pub fn status_ru(&self) -> Option<&'static str> {
        if self.hung {
            Some("Не отвечает")
        } else if self.efficiency {
            Some("Эффективный режим")
        } else {
            None
        }
    }

    pub fn disk_bps(&self) -> u64 {
        self.disk_r.saturating_add(self.disk_w)
    }
}

#[derive(Clone, Debug, Default)]
pub struct PerfInfo {
    pub commit_total: u64,
    pub commit_limit: u64,
    pub cache: u64,
    pub paged_pool: u64,
    pub nonpaged_pool: u64,
    pub handles: u32,
    pub processes: u32,
    pub threads: u32,
}

#[derive(Clone, Debug, Default)]
pub struct DiskInfo {
    pub index: usize,
    pub mount: String,
    pub letter: String,
    pub label: String,
    pub fs: String,
    pub kind: String,
    pub total: u64,
    pub avail: u64,
    pub read_bps: u64,
    pub write_bps: u64,
    pub active_pct: Option<f32>,
    pub avg_response_ms: Option<f32>,
    pub is_system: bool,
}

impl DiskInfo {
    pub fn title_ru(&self) -> String {
        format!("Диск {} ({})", self.index, self.letter)
    }

    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.avail)
    }
}

#[derive(Clone, Debug, Default)]
pub struct NetInfo {
    pub name: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub total_rx: u64,
    pub total_tx: u64,
    pub mac: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub link_speed_bps: Option<u64>,
    pub is_wifi: bool,
    pub connected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GpuInfo {
    pub index: usize,
    pub name: String,
    pub vendor: String,
    pub usage: Option<f32>,
    pub mem_used: Option<u64>,
    pub mem_total: Option<u64>,
    pub pci: String,
}

impl GpuInfo {
    pub fn title_ru(&self) -> String {
        format!("Графический процессор {}", self.index)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SessionInfo {
    pub session_id: u32,
    pub user: String,
    pub domain: String,
    pub state: String,
    pub active: bool,
}

impl SessionInfo {
    pub fn full_name(&self) -> String {
        if self.domain.is_empty() {
            self.user.clone()
        } else {
            format!("{}\\{}", self.domain, self.user)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ServiceEntry {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub status: u32,
    pub pid: u32,
    pub state_text: String,
    pub can_stop: bool,
    pub can_start: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub exe: Option<String>,
    pub publisher: String,
    pub scope: String,
    pub enabled: bool,
    pub kind: String,
    pub hive: u8,
    pub approved_subkey: String,
}

#[derive(Clone, Debug, Default)]
pub struct AppHistEntry {
    pub name: String,
    pub exe: String,
    pub cpu_time_ms: u64,
    pub peak_memory: u64,
    pub last_memory: u64,
    pub processes: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub procs: Vec<ProcInfo>,
    pub cpu_total: f32,
    pub cpu_cores: Vec<f32>,
    pub cpu_brand: String,
    pub cpu_freq_mhz: u64,
    pub cpu_base_mhz: u64,
    pub cores_physical: usize,
    pub cores_logical: usize,
    pub mem_total: u64,
    pub mem_used: u64,
    pub mem_avail: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub perf: PerfInfo,
    pub uptime: u64,
    pub disks: Vec<DiskInfo>,
    pub nets: Vec<NetInfo>,
    pub gpus: Vec<GpuInfo>,
    pub sessions: Vec<SessionInfo>,
    pub total_procs: usize,
    pub total_threads: u32,
    pub total_handles: u32,
    pub is_admin: bool,
    pub sample_ms: u64,
}

impl Snapshot {
    pub fn mem_pct(&self) -> f32 {
        if self.mem_total == 0 {
            0.0
        } else {
            self.mem_used as f32 * 100.0 / self.mem_total as f32
        }
    }

    pub fn gpu_usage_max(&self) -> f32 {
        self.gpus
            .iter()
            .filter_map(|g| g.usage)
            .fold(0.0f32, f32::max)
    }

    pub fn disk_total_bps(&self) -> u64 {
        self.disks
            .iter()
            .map(|d| d.read_bps.saturating_add(d.write_bps))
            .sum()
    }

    pub fn net_total_bps(&self) -> f64 {
        self.nets.iter().map(|n| n.rx_bps + n.tx_bps).sum()
    }

    pub fn process_by_pid(&self, pid: u32) -> Option<&ProcInfo> {
        self.procs.iter().find(|p| p.pid == pid)
    }

    pub fn descendants(&self, pid: u32) -> Vec<u32> {
        let mut out = vec![pid];
        let mut i = 0;
        while i < out.len() {
            let parent = out[i];
            for p in &self.procs {
                if p.parent_pid == Some(parent) && !out.contains(&p.pid) {
                    out.push(p.pid);
                }
            }
            i += 1;
        }
        out
    }

    pub fn services_hint_for_pid(&self, pid: u32) -> Option<&str> {
        self.procs
            .iter()
            .find(|p| p.pid == pid)
            .and_then(|p| p.service_hint.as_deref())
    }
}

pub const HISTORY_LEN: usize = 60;

#[derive(Clone, Debug, Default)]
pub struct History {
    pub cpu_total: Vec<f32>,
    pub cpu_cores: Vec<Vec<f32>>,
    pub mem_used: Vec<u64>,
    pub mem_commit: Vec<u64>,
    pub mem_avail: Vec<u64>,
    pub disk_r: Vec<Vec<u64>>,
    pub disk_w: Vec<Vec<u64>>,
    pub disk_total: Vec<u64>,
    pub net_rx: Vec<Vec<f64>>,
    pub net_tx: Vec<Vec<f64>>,
    pub net_total: Vec<f64>,
    pub gpu_usage: Vec<Vec<f32>>,
    pub gpu_mem: Vec<Vec<u64>>,
}

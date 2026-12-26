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


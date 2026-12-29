use crate::theme::ThemeMode;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Skin {
    #[default]
    Windows11,
    RustyFiles,
    Neon,
}

impl Skin {
    pub fn as_str(self) -> &'static str {
        match self {
            Skin::Windows11 => "windows11",
            Skin::RustyFiles => "rustyfiles",
            Skin::Neon => "neon",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "windows11" => Some(Skin::Windows11),
            "rustyfiles" => Some(Skin::RustyFiles),
            "neon" => Some(Skin::Neon),
            _ => None,
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            Skin::Windows11 => "Windows 11",
            Skin::RustyFiles => "RustyFiles",
            Skin::Neon => "Neon",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RenderMode {
    #[default]
    Cpu,
    Gpu,
}

impl RenderMode {
    pub fn as_str(self) -> &'static str {
        match self {
            RenderMode::Cpu => "cpu",
            RenderMode::Gpu => "gpu",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "cpu" | "software" | "soft" => Some(RenderMode::Cpu),
            "gpu" | "glow" | "opengl" | "gl" => Some(RenderMode::Gpu),
            _ => None,
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            RenderMode::Cpu => "ЦП (программный)",
            RenderMode::Gpu => "GPU (OpenGL)",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub interval_ms: u64,
    pub always_on_top: bool,
    pub skin: Skin,
    pub renderer: RenderMode,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            interval_ms: 1000,
            always_on_top: false,
            skin: Skin::Windows11,
            renderer: RenderMode::Cpu,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("RUSTTASK_CONFIG_DIR") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir).join("settings.cfg"));
        }
    }
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("RustTask").join("settings.cfg"))
}

impl AppSettings {
    pub fn load() -> Self {
        let mut s = Self::default();
        let Some(path) = config_path() else {
            return s;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return s;
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "theme" => {
                    if let Some(t) = ThemeMode::parse(v) {
                        s.theme = t;
                    }
                }
                "interval_ms" => {
                    if let Ok(n) = v.parse::<u64>() {
                        if (250..=10_000).contains(&n) {
                            s.interval_ms = n;
                        }
                    }
                }
                "always_on_top" => s.always_on_top = v == "true",
                "skin" => {
                    if let Some(kind) = Skin::parse(v) {
                        s.skin = kind;
                    }
                }
                "renderer" => {
                    if let Some(mode) = RenderMode::parse(v) {
                        s.renderer = mode;
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text = format!(
            "theme={}\ninterval_ms={}\nalways_on_top={}\nskin={}\nrenderer={}\n",
            self.theme.as_str(),
            self.interval_ms,
            self.always_on_top,
            self.skin.as_str(),
            self.renderer.as_str()
        );
        let _ = std::fs::write(path, text);
    }
}

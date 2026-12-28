use super::file_version_info;
use super::reg::{hive_root, reg_enum_values, reg_get_binary};
use super::system::expand_env;
use super::util::wide;
use crate::model::StartupEntry;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE,
};

const APPROVED_ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
const ACCESS_DENIED_RU: &str = "Отказано в доступе. Запустите приложение от имени администратора.";

struct RunSource {
    subkey: &'static str,
    scope: &'static str,
    kind: &'static str,
    hive: u8,
    approved: &'static str,
}

pub fn enum_startup() -> Vec<StartupEntry> {
    let mut out = Vec::new();
    let sources = [
        RunSource {
            subkey: r"Software\Microsoft\Windows\CurrentVersion\Run",
            scope: "Пользователь",
            kind: "Run",
            hive: 0,
            approved: "Run",
        },
        RunSource {
            subkey: r"Software\Microsoft\Windows\CurrentVersion\Run",
            scope: "Все пользователи",
            kind: "Run",
            hive: 1,
            approved: "Run",
        },
        RunSource {
            subkey: r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            scope: "Пользователь",
            kind: "Run32",
            hive: 0,
            approved: "Run32",
        },
        RunSource {
            subkey: r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            scope: "Все пользователи",
            kind: "Run32",
            hive: 1,
            approved: "Run32",
        },
    ];
    for s in &sources {
        for (vname, raw_cmd) in reg_enum_values(hive_root(s.hive), s.subkey) {
            let command = expand_env(&raw_cmd);
            let exe = extract_exe(&command);
            let publisher = exe.as_deref().map(|e| file_version_info(e).company).unwrap_or_default();
            let enabled = approved_enabled(s.hive, s.approved, &vname);
            out.push(StartupEntry {
                name: vname,
                command,
                exe,
                publisher,
                scope: s.scope.to_string(),
                enabled,
                kind: s.kind.to_string(),
                hive: s.hive,
                approved_subkey: s.approved.to_string(),
            });
        }
    }
    for (dir, hive, scope) in startup_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if !path.is_file() {
                continue;
            }
            let attrs = ent.metadata().map(|m| m.file_attributes()).unwrap_or(0);
            // скрытые/системные файлы вроде desktop.ini не элементы автозагрузки
            if attrs & (0x2 | 0x4) != 0 {
                continue;
            }
            let Some(fname) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| fname.clone());
            let cmd = path.to_string_lossy().into_owned();
            let publisher = file_version_info(&cmd).company;
            let enabled = approved_enabled(hive, "StartupFolder", &fname);
            out.push(StartupEntry {
                name,
                command: cmd.clone(),
                exe: Some(cmd),
                publisher,
                scope: scope.to_string(),
                enabled,
                kind: "Folder".to_string(),
                hive,
                approved_subkey: "StartupFolder".to_string(),
            });
        }
    }
    out.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.scope.cmp(&b.scope))
    });
    out
}

pub fn set_startup_enabled(entry: &StartupEntry, enable: bool) -> Result<(), String> {
    let root = hive_root(entry.hive);
    let sub = wide(&format!(r"{}\{}", APPROVED_ROOT, entry.approved_subkey));
    let value_name = if entry.kind == "Folder" {
        Path::new(&entry.command)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| entry.name.clone())
    } else {
        entry.name.clone()
    };
    let value = wide(&value_name);
    let mut data: Vec<u8> = Vec::with_capacity(12);
    if enable {
        data.extend_from_slice(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    } else {
        data.extend_from_slice(&[0x03, 0, 0, 0]);
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let ft = secs.saturating_add(11_644_473_600).saturating_mul(10_000_000);
        data.extend_from_slice(&ft.to_le_bytes());
    }
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let mut disp: u32 = 0;
        let rc = RegCreateKeyExW(
            root,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            &mut disp,
        );
        if rc != ERROR_SUCCESS {
            return Err(access_err(&entry.name, rc));
        }
        let rc = RegSetValueExW(hkey, value.as_ptr(), 0, REG_BINARY, data.as_ptr(), data.len() as u32);
        RegCloseKey(hkey);
        if rc != ERROR_SUCCESS {
            return Err(access_err(&entry.name, rc));
        }
    }
    Ok(())
}

fn access_err(name: &str, code: u32) -> String {
    if code == ERROR_ACCESS_DENIED {
        ACCESS_DENIED_RU.into()
    } else {
        format!("Не удалось изменить автозагрузку «{}» (код {}).", name, code)
    }
}

fn approved_enabled(hive: u8, subkey: &str, value: &str) -> bool {
    let path = format!(r"{}\{}", APPROVED_ROOT, subkey);
    match reg_get_binary(hive_root(hive), &path, value) {
        Some(d) if !d.is_empty() => (d[0] & 0x01) == 0,
        _ => true,
    }
}

fn startup_dirs() -> Vec<(PathBuf, u8, &'static str)> {
    let mut dirs = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        dirs.push((
            PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            0,
            "Пользователь",
        ));
    }
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push((
            PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            1,
            "Все пользователи",
        ));
    }
    dirs
}

fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    let h = hay.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

fn extract_exe(command: &str) -> Option<String> {
    let cmd = command.trim();
    if cmd.is_empty() {
        return None;
    }
    if let Some(rest) = cmd.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            let p = rest[..end].trim();
            if !p.is_empty() {
                return Some(p.to_string());
            }
        }
    }
    let first = cmd.split_whitespace().next().unwrap_or("");
    if first.is_empty() {
        return None;
    }
    let fl = first.to_lowercase();
    if [".exe", ".bat", ".cmd", ".com", ".lnk", ".url"].iter().any(|e| fl.ends_with(e)) {
        return Some(first.to_string());
    }
    if let Some(pos) = find_ci(cmd, ".exe") {
        let end = pos + 4;
        let boundary = cmd[end..].chars().next().map_or(true, |c| c.is_whitespace() || c == '"' || c == ',');
        if boundary && !cmd[..end].contains('"') {
            return Some(cmd[..end].trim().to_string());
        }
    }
    Some(first.to_string())
}

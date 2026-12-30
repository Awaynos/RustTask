use super::caches::Caches;
use crate::model::{GroupKind, ProcInfo, WindowInfo};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use sysinfo::{Pid, Process, System};

pub(super) struct BuildCtx<'a> {
    pub windows: &'a HashMap<u32, WindowInfo>,
    pub efficiency: &'a HashSet<u32>,
    pub dt: f64,
    pub logical: f32,
    pub win_prefix: &'a str,
}

pub(super) fn win_prefix() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    format!("{}\\", root.trim_end_matches(['\\', '/']).to_lowercase())
}

pub(super) fn build_procs(sys: &System, caches: &mut Caches, ctx: &BuildCtx) -> Vec<ProcInfo> {
    let mut pids: Vec<Pid> = sys.processes().keys().copied().collect();
    pids.sort_by_key(|p| p.as_u32());
    let mut out = Vec::with_capacity(pids.len());
    for pid in pids {
        let Some(p) = sys.process(pid) else {
            continue;
        };
        out.push(build_one(p, pid.as_u32(), caches, ctx));
    }
    out
}

fn build_one(p: &Process, pid: u32, caches: &mut Caches, ctx: &BuildCtx) -> ProcInfo {
    let raw_name = p.name().to_string_lossy().trim().to_string();
    let exe = p.exe().filter(|e| !e.as_os_str().is_empty()).map(|e| e.to_string_lossy().into_owned());
    let name = if raw_name.is_empty() {
        exe.as_deref()
            .and_then(|e| Path::new(e).file_name())
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("PID {}", pid))
    } else {
        raw_name
    };
    let lower = name.to_lowercase();
    let cmd = p.cmd().iter().map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" ");
    let cpu_raw = p.cpu_usage();
    let cpu = if cpu_raw.is_finite() {
        (cpu_raw / ctx.logical).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let du = p.disk_usage();
    let session_id = p.session_id().map(|s| s.as_u32()).unwrap_or(0);

    let exe_lower = exe.as_deref().unwrap_or("").to_lowercase();
    let winfo = ctx.windows.get(&pid);
    let is_explorer = lower == "explorer.exe";
    let is_app = winfo.is_some()
        || (is_explorer && session_id != 0)
        || (lower == "rustyfiles.exe" && ctx.windows.contains_key(&pid));
    let window_title = if is_explorer { None } else { winfo.map(|w| w.title.clone()) };
    let hung = winfo.map(|w| w.hung).unwrap_or(false);
    let in_windows_dir = !exe_lower.is_empty() && exe_lower.starts_with(ctx.win_prefix);
    let category = if is_app {
        GroupKind::Apps
    } else if session_id == 0 || in_windows_dir || is_system_name(&lower) {
        GroupKind::Windows
    } else {
        GroupKind::Background
    };
    let app_key = if category == GroupKind::Apps { Some(lower.clone()) } else { None };
    let protected = pid == 0 || pid == 4 || is_system_name(&lower) || is_protected_name(&lower);
    let efficiency = ctx.efficiency.contains(&pid) && !protected;

    if let Some(e) = exe.as_deref() {
        caches.ensure_meta(e);
    }
    let meta = exe.as_deref().and_then(|e| caches.meta.get(e));
    let publisher = meta.map(|m| m.company.clone()).unwrap_or_default();
    let description = meta.map(|m| m.description.clone()).unwrap_or_default();

    let mut service_hint = None;
    let display = if is_explorer && session_id != 0 {
        "Проводник".to_string()
    } else if let Some(d) = special_display(&lower) {
        d.to_string()
    } else if lower == "svchost.exe" {
        let hint = caches.service_map().get(&pid).cloned();
        match &hint {
            Some(s) => {
                service_hint = Some(s.clone());
                format!("Служба узла: {}", s)
            }
            None => "Служба узла".to_string(),
        }
    } else if !description.is_empty() {
        description
    } else {
        strip_exe(&name)
    };

    ProcInfo {
        pid,
        name,
        display,
        publisher,
        exe,
        cmd,
        memory: p.memory(),
        cpu,
        gpu: p.gpu_usage().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 100.0)),
        gpu_mem: p.gpu_memory(),
        disk_r: super::system::rate(du.read_bytes as f64, ctx.dt),
        disk_w: super::system::rate(du.written_bytes as f64, ctx.dt),
        user: resolve_user(p, caches),
        session_id,
        cpu_time_ms: p.accumulated_cpu_time(),
        run_time: p.run_time(),
        start_time: p.start_time(),
        parent_pid: p.parent().map(|x| x.as_u32()),
        is_app,
        hung,
        window_title,
        category,
        app_key,
        efficiency,
        service_hint,
        protected,
    }
}

fn resolve_user(p: &Process, caches: &mut Caches) -> String {
    let Some(uid) = p.user_id() else {
        return "—".to_string();
    };
    let sid = uid.to_string();
    if sid.is_empty() {
        return "—".to_string();
    }
    caches.ensure_sid(&sid);
    caches.sids.get(&sid).and_then(|v| v.clone()).unwrap_or_else(|| sid.clone())
}

fn special_display(lower: &str) -> Option<&'static str> {
    match lower {
        "system" => Some("Система"),
        "registry" => Some("Реестр"),
        "memory compression" => Some("Сжатие памяти"),
        "secure system" => Some("Безопасная система"),
        "idle" | "system idle process" | "[system process]" => Some("Простой системы"),
        _ => None,
    }
}

fn is_system_name(lower: &str) -> bool {
    matches!(
        lower,
        "system" | "registry" | "memory compression" | "secure system" | "idle" | "system idle process" | "[system process]"
    )
}

fn is_protected_name(lower: &str) -> bool {
    matches!(
        lower,
        "smss.exe" | "csrss.exe" | "wininit.exe" | "winlogon.exe" | "services.exe" | "lsass.exe" | "fontdrvhost.exe"
    )
}

fn strip_exe(name: &str) -> String {
    let t = name.trim();
    if t.len() > 4 && t.as_bytes()[t.len() - 4..].eq_ignore_ascii_case(b".exe") {
        t[..t.len() - 4].to_string()
    } else {
        t.to_string()
    }
}

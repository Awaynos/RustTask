use crate::model::{DiskInfo, GpuInfo, NetInfo};
use std::net::IpAddr;
use sysinfo::{Disk, DiskKind, Disks, Gpus, Networks};

pub(super) fn rate(v: f64, dt: f64) -> u64 {
    if dt > 0.0 && v > 0.0 {
        (v / dt).round() as u64
    } else {
        0
    }
}

fn rate_f(v: u64, dt: f64) -> f64 {
    if dt > 0.0 {
        v as f64 / dt
    } else {
        0.0
    }
}

pub(super) fn read_disks(disks: Option<&Disks>, dt: f64) -> Vec<DiskInfo> {
    let Some(disks) = disks else {
        return Vec::new();
    };
    let mut list: Vec<&Disk> = disks.iter().collect();
    list.sort_by_key(|d| d.mount_point().to_string_lossy().to_lowercase());
    let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let sys_drive = sys_drive.trim().trim_end_matches(['\\', '/']);
    list.into_iter()
        .enumerate()
        .map(|(index, d)| {
            let mount = d.mount_point().to_string_lossy().into_owned();
            let trimmed = mount.trim_end_matches(['\\', '/']);
            let kind = match d.kind() {
                DiskKind::SSD => "SSD",
                DiskKind::HDD => "HDD",
                _ => "—",
            };
            let usage = d.usage();
            DiskInfo {
                index,
                letter: trimmed.to_string(),
                label: d.name().to_string_lossy().trim().to_string(),
                fs: d.file_system().to_string_lossy().trim().to_string(),
                kind: kind.to_string(),
                total: d.total_space(),
                avail: d.available_space(),
                read_bps: rate(usage.read_bytes as f64, dt),
                write_bps: rate(usage.written_bytes as f64, dt),
                active_pct: None,
                avg_response_ms: None,
                is_system: trimmed.eq_ignore_ascii_case(sys_drive),
                mount,
            }
        })
        .collect()
}

pub(super) fn apply_disk_perf(disks: &mut [DiskInfo], perf: &std::collections::HashMap<String, (f32, f32)>) {
    let single = disks.len() == 1;
    for d in disks.iter_mut() {
        let letter = d.letter.trim();
        if letter.is_empty() {
            continue;
        }
        let hit = perf
            .iter()
            .find(|(name, _)| name.split_whitespace().any(|t| t.eq_ignore_ascii_case(letter)))
            .or_else(|| if single { perf.get_key_value("_Total") } else { None });
        if let Some((_, (active, response))) = hit {
            d.active_pct = Some(*active);
            d.avg_response_ms = Some(*response);
        }
    }
}

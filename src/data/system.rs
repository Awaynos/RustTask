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

pub(super) fn read_nets(networks: Option<&Networks>, dt: f64) -> Vec<NetInfo> {
    let Some(networks) = networks else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, data) in networks.iter() {
        let mut v4 = Vec::new();
        let mut v6 = Vec::new();
        for n in data.ip_networks() {
            match n.addr {
                IpAddr::V4(a) if !a.is_loopback() => v4.push(a.to_string()),
                IpAddr::V6(a) if !a.is_loopback() => v6.push(a.to_string()),
                _ => {}
            }
        }
        if v4.is_empty() {
            continue;
        }
        v4.sort();
        v4.dedup();
        v6.sort();
        v6.dedup();
        let name = name.to_string_lossy().into_owned();
        let lower = name.to_lowercase();
        let is_wifi = lower.contains("wi-fi") || lower.contains("wlan") || lower.contains("wireless");
        let raw_mac = data.mac_address().0;
        let mac = if raw_mac == [0; 6] {
            String::new()
        } else {
            raw_mac.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(":")
        };
        out.push(NetInfo {
            rx_bps: rate_f(data.received(), dt),
            tx_bps: rate_f(data.transmitted(), dt),
            total_rx: data.total_received(),
            total_tx: data.total_transmitted(),
            mac,
            ipv4: v4,
            ipv6: v6,
            link_speed_bps: data.transmit_link_speed().filter(|&v| v > 0),
            is_wifi,
            connected: true,
            name,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub(super) fn read_gpus(gpus: Option<&Gpus>) -> Vec<GpuInfo> {
    let Some(gpus) = gpus else {
        return Vec::new();
    };
    gpus.iter()
        .enumerate()
        .map(|(index, g)| {
            let vendor = g.vendor().unwrap_or("").trim().to_string();
            let model = g.model().unwrap_or("").trim().to_string();
            let name = if !model.is_empty() {
                model
            } else if !vendor.is_empty() {
                vendor.clone()
            } else {
                format!("Графический процессор {}", index)
            };
            let p = g.pci();
            let pci = if p.domain == 0 && p.bus == 0 && p.device == 0 && p.function == 0 {
                String::new()
            } else {
                format!("{:04x}:{:02x}:{:02x}.{}", p.domain, p.bus, p.device, p.function)
            };
            GpuInfo {
                index,
                name,
                vendor,
                usage: g.usage().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 100.0)),
                mem_used: g.used_memory(),
                mem_total: g.total_memory(),
                pci,
            }
        })
        .collect()
}

use egui::{pos2, vec2, Color32, Rect, Ui};

use crate::fmt::{fmt_dec, fmt_gb, fmt_gb_value, fmt_pct, fmt_rate_disk, fmt_rate_net};
use crate::model::{History, Snapshot};
use crate::theme::Palette;

use super::common;
use super::cpu::{STATS_W, WIDE_MIN};
use super::stats;

fn simple_page(
    ui: &mut Ui,
    body: Rect,
    p: &Palette,
    values: &[f32],
    max: f32,
    color: Color32,
    label: &str,
    items: &[(&str, String)],
    chart_frac: f32,
    list_mode: bool,
) {
    if body.height() < 40.0 {
        return;
    }
    if body.width() >= WIDE_MIN {
        let stats_rect = Rect::from_min_size(pos2(body.right() - STATS_W, body.top()), vec2(STATS_W, body.height()));
        stats::draw_divider(ui, p, stats_rect.left() - 9.0, body.top(), body.bottom());
        if list_mode {
            stats::draw_list(ui, stats_rect, p, items, 42.0);
        } else {
            stats::draw_grid(ui, stats_rect, p, items, 38.0);
        }
        let chart_w = body.width() - STATS_W - 18.0;
        let chart_h = (body.height() * chart_frac).clamp(170.0, 360.0);
        let chart = Rect::from_min_size(body.min, vec2(chart_w, chart_h));
        common::chart(ui, chart, p, values, max, color, label);
    } else {
        let chart_h = (body.height() * 0.32).clamp(120.0, 180.0);
        let chart = Rect::from_min_size(body.min, vec2(body.width(), chart_h));
        common::chart(ui, chart, p, values, max, color, label);
        let stats_top = chart.bottom() + 10.0;
        if stats_top + 30.0 <= body.bottom() {
            let stats_rect = Rect::from_min_max(pos2(body.left(), stats_top), body.max);
            if list_mode {
                stats::draw_list(ui, stats_rect, p, items, 36.0);
            } else {
                stats::draw_grid(ui, stats_rect, p, items, 34.0);
            }
        }
    }
}

pub fn mem(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History) {
    let title = fmt_gb(snap.mem_total);
    let sub = format!("Используется {} из {}", fmt_gb(snap.mem_used), fmt_gb(snap.mem_total));
    let body = common::detail_header(ui, rect, p, &title, &sub);
    let values: Vec<f32> = hist.mem_used.iter().map(|&b| fmt_gb_value(b) as f32).collect();
    let max = fmt_gb_value(snap.mem_total).max(1.0) as f32;
    let label = fmt_gb(snap.mem_total);
    let items = vec![
        ("Используется", fmt_gb(snap.mem_used)),
        ("Доступно", fmt_gb(snap.mem_avail)),
        ("Всего", fmt_gb(snap.mem_total)),
        ("Выделено", fmt_gb(snap.perf.commit_total)),
        ("Файл подкачки", format!("{} / {}", fmt_gb(snap.swap_used), fmt_gb(snap.swap_total))),
        ("Кэш", fmt_gb(snap.perf.cache)),
    ];
    simple_page(ui, body, p, &values, max, p.mem, &label, &items, 0.62, false);
}

pub fn disk(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, i: usize) {
    let Some(d) = snap.disks.get(i) else {
        return;
    };
    let title = d.title_ru();
    let mut parts: Vec<String> = Vec::new();
    if !d.kind.trim().is_empty() {
        parts.push(d.kind.clone());
    }
    if !d.fs.trim().is_empty() {
        parts.push(d.fs.clone());
    }
    if !d.letter.trim().is_empty() {
        parts.push(d.letter.clone());
    }
    let sub = if parts.is_empty() { "—".to_string() } else { parts.join(" · ") };
    let body = common::detail_header(ui, rect, p, &title, &sub);

    let r = hist.disk_r.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
    let w = hist.disk_w.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
    let n = r.len().max(w.len());
    let mut values = Vec::with_capacity(n);
    let mut mx = 0.0f32;
    for k in 0..n {
        let rb = r.get(k).copied().unwrap_or(0);
        let wb = w.get(k).copied().unwrap_or(0);
        let v = rb.saturating_add(wb) as f32 / 1_048_576.0;
        if v > mx {
            mx = v;
        }
        values.push(v);
    }
    let max = (mx * 1.15).max(1.0);
    let label = fmt_rate_disk(d.read_bps.saturating_add(d.write_bps));
    let volume = if !d.label.trim().is_empty() {
        d.label.clone()
    } else if !d.mount.trim().is_empty() {
        d.mount.clone()
    } else if !d.letter.trim().is_empty() {
        d.letter.clone()
    } else {
        "—".into()
    };
    let active = d.active_pct.map(fmt_pct).unwrap_or_else(|| "—".to_string());
    let response = d
        .avg_response_ms
        .map(|ms| format!("{} мс", fmt_dec(ms as f64, if ms < 10.0 { 1 } else { 0 })))
        .unwrap_or_else(|| "—".to_string());
    let items = vec![
        ("Активное время", active),
        ("Среднее время отклика", response),
        ("Чтение", fmt_rate_disk(d.read_bps)),
        ("Запись", fmt_rate_disk(d.write_bps)),
        ("Ёмкость", fmt_gb(d.total)),
        ("Свободно", fmt_gb(d.avail)),
        ("Тип", if d.kind.trim().is_empty() { "—".into() } else { d.kind.clone() }),
        ("Файловая система", if d.fs.trim().is_empty() { "—".into() } else { d.fs.clone() }),
        ("Том", volume),
    ];
    simple_page(ui, body, p, &values, max, p.disk, &label, &items, 0.5, false);
}

pub fn net(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, i: usize) {
    let Some(n) = snap.nets.get(i) else {
        return;
    };
    let title = if n.name.trim().is_empty() { format!("Сеть {}", i + 1) } else { n.name.clone() };
    let sub = if n.is_wifi { "Wi-Fi".to_string() } else { "Ethernet".to_string() };
    let body = common::detail_header(ui, rect, p, &title, &sub);

    let rx = hist.net_rx.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
    let tx = hist.net_tx.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
    let len = rx.len().max(tx.len());
    let mut values = Vec::with_capacity(len);
    let mut mx = 0.0f32;
    for k in 0..len {
        let a = rx.get(k).copied().unwrap_or(0.0);
        let b = tx.get(k).copied().unwrap_or(0.0);
        let v = ((a + b) * 8.0 / 1_000_000.0) as f32;
        if v > mx {
            mx = v;
        }
        values.push(v);
    }
    let max = (mx * 1.15).max(1.0);
    let label = fmt_rate_net(n.rx_bps + n.tx_bps);
    let link = n
        .link_speed_bps
        .filter(|s| *s > 0)
        .map(|s| fmt_rate_net(s as f64 / 8.0))
        .unwrap_or_else(|| "—".into());
    let ipv4 = if n.ipv4.is_empty() { "—".to_string() } else { n.ipv4.join(", ") };
    let ipv6 = n.ipv6.first().cloned().unwrap_or_else(|| "—".to_string());
    let items = vec![
        ("Отправка", fmt_rate_net(n.tx_bps)),
        ("Приём", fmt_rate_net(n.rx_bps)),
        ("Адаптер", if n.name.trim().is_empty() { "—".into() } else { n.name.clone() }),
        ("Скорость канала", link),
        ("IPv4", ipv4),
        ("IPv6", ipv6),
        ("MAC", if n.mac.trim().is_empty() { "—".into() } else { n.mac.clone() }),
    ];
    simple_page(ui, body, p, &values, max, p.net, &label, &items, 0.48, false);
}

pub fn gpu(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, i: usize) {
    let Some(g) = snap.gpus.get(i) else {
        return;
    };
    let title = if g.name.trim().is_empty() { g.title_ru() } else { g.name.clone() };
    let sub = if g.vendor.trim().is_empty() { g.title_ru() } else { g.vendor.clone() };
    let body = common::detail_header(ui, rect, p, &title, &sub);

    let values = hist.gpu_usage.get(i).cloned().unwrap_or_default();
    let label = g.usage.map(fmt_pct).unwrap_or_else(|| "—".to_string());
    let items = vec![
        ("Использование", g.usage.map(fmt_pct).unwrap_or_else(|| "—".into())),
        ("Выделенная память", g.mem_used.map(fmt_gb).unwrap_or_else(|| "—".into())),
        ("Всего памяти", g.mem_total.map(fmt_gb).unwrap_or_else(|| "—".into())),
        ("Модель", if g.name.trim().is_empty() { "—".into() } else { g.name.clone() }),
        ("Производитель", if g.vendor.trim().is_empty() { "—".into() } else { g.vendor.clone() }),
    ];
    simple_page(ui, body, p, &values, 100.0, p.gpu, &label, &items, 0.48, true);
}

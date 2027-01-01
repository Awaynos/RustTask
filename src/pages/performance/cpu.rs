use egui::{pos2, vec2, Align2, Rect, Ui};

use crate::fmt::{fmt_mhz, fmt_num, fmt_pct, fmt_uptime, plural_ru};
use crate::model::{History, Snapshot};
use crate::theme::{f_reg, Palette};
use crate::widgets::{self, ChartOpts};

use super::common;
use super::stats;

pub const WIDE_MIN: f32 = 600.0;
pub const STATS_W: f32 = 280.0;

pub fn draw(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, scroll: &mut f32) {
    let title = if snap.cpu_brand.trim().is_empty() { "ЦП".to_string() } else { snap.cpu_brand.clone() };
    let sub = subtitle(snap);
    let body = common::detail_header(ui, rect, p, &title, &sub);
    if body.height() < 40.0 {
        return;
    }
    let items = stat_items(snap);
    if rect.width() >= WIDE_MIN {
        let stats_rect = Rect::from_min_size(pos2(rect.right() - STATS_W, body.top()), vec2(STATS_W, body.height()));
        stats::draw_divider(ui, p, stats_rect.left() - 9.0, body.top(), body.bottom());
        stats::draw_grid(ui, stats_rect, p, &items, 38.0);
        let left = Rect::from_min_max(body.min, pos2(body.left() + rect.width() - STATS_W - 18.0, body.bottom()));
        let chart_h = 168.0_f32.min(left.height() * 0.42).max(110.0);
        let chart = Rect::from_min_size(left.min, vec2(left.width(), chart_h));
        common::chart(ui, chart, p, &hist.cpu_total, 100.0, p.cpu, "100 %");
        let grid_top = chart.bottom() + 14.0;
        if grid_top + 40.0 <= left.bottom() {
            let grid = Rect::from_min_max(pos2(left.left(), grid_top), left.max);
            draw_cores(ui, grid, p, snap, hist);
        }
    } else {
        draw_narrow(ui, body, p, snap, hist, &items, scroll);
    }
}

fn core_grid_layout(width: f32, n: usize) -> (usize, usize, f32, f32) {
    let cols = ((width / 120.0).floor() as usize).clamp(4, 8).min(n.max(1)).max(1);
    let rows = (n + cols - 1) / cols;
    let gap = 8.0;
    let cell_w = (width - (cols as f32 - 1.0) * gap) / cols as f32;
    let cell_h = 72.0_f32;
    (cols, rows, cell_w, cell_h)
}

fn draw_narrow(ui: &mut Ui, body: Rect, p: &Palette, snap: &Snapshot, hist: &History, items: &[(&str, String)], scroll: &mut f32) {
    let n = hist.cpu_cores.len().max(snap.cpu_cores.len());
    let chart_h = 140.0_f32;
    let stat_rows = (items.len() + 1) / 2;
    let stats_h = stat_rows as f32 * 34.0;
    let (_, core_rows, _, _) = core_grid_layout(body.width(), n);
    let cores_h = if n > 0 { core_rows as f32 * 72.0 + (core_rows as f32 - 1.0).max(0.0) * 8.0 } else { 0.0 };
    let content_h = chart_h + 8.0 + stats_h + if n > 0 { 10.0 + cores_h } else { 0.0 } + 4.0;
    let view_h = body.height();
    common::apply_wheel(ui, body, scroll, content_h, view_h);
    let max_scroll = (content_h - view_h).max(0.0);
    *scroll = scroll.clamp(0.0, max_scroll);
    let top = body.top() - *scroll;

    let clip = body.intersect(ui.clip_rect());
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(clip);
        let chart = Rect::from_min_size(pos2(body.left(), top), vec2(body.width(), chart_h));
        common::chart(ui, chart, p, &hist.cpu_total, 100.0, p.cpu, "100 %");
        let stats_top = top + chart_h + 8.0;
        let stats_rect = Rect::from_min_size(pos2(body.left(), stats_top), vec2(body.width(), stats_h));
        stats::draw_grid(ui, stats_rect, p, items, 34.0);
        if n > 0 {
            let grid_top = stats_top + stats_h + 10.0;
            let grid = Rect::from_min_size(pos2(body.left(), grid_top), vec2(body.width(), cores_h));
            draw_cores_exact(ui, grid, p, snap, hist, 72.0);
        }
    });
    let track = Rect::from_min_max(pos2(body.right() - 8.0, body.top() + 2.0), pos2(body.right(), body.bottom() - 2.0));
    common::scrollbar(ui, p, track, *scroll, content_h, view_h);
}

fn subtitle(snap: &Snapshot) -> String {
    if snap.cores_logical == 0 {
        return "—".into();
    }
    let logical = plural_ru(
        snap.cores_logical,
        "логический процессор",
        "логических процессора",
        "логических процессоров",
    );
    if snap.cores_physical == 0 {
        return logical;
    }
    format!("{}, {}", plural_ru(snap.cores_physical, "ядро", "ядра", "ядер"), logical)
}

fn stat_items(snap: &Snapshot) -> Vec<(&'static str, String)> {
    let procs = if snap.total_procs > 0 { snap.total_procs } else { snap.procs.len() };
    let opt_mhz = |v: u64| if v == 0 { "—".to_string() } else { fmt_mhz(v) };
    let opt_num = |v: usize| if v == 0 { "—".to_string() } else { v.to_string() };
    vec![
        ("Использование", fmt_pct(snap.cpu_total)),
        ("Скорость", opt_mhz(snap.cpu_freq_mhz)),
        ("Процессы", fmt_num(procs as u64)),
        ("Потоки", fmt_num(snap.total_threads as u64)),
        ("Дескрипторы", fmt_num(snap.total_handles as u64)),
        ("Время работы", fmt_uptime(snap.uptime)),
        ("Базовая скорость", opt_mhz(snap.cpu_base_mhz)),
        ("Ядра", opt_num(snap.cores_physical)),
        ("Логические процессоры", opt_num(snap.cores_logical)),
        ("Виртуализация", "—".into()),
        ("Кэш L1", "—".into()),
        ("Кэш L2", "—".into()),
        ("Кэш L3", "—".into()),
    ]
}

fn draw_cores(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History) {
    let n = hist.cpu_cores.len().max(snap.cpu_cores.len());
    if n == 0 || rect.height() < 40.0 || rect.width() < 80.0 {
        return;
    }
    let (_, rows, _, _) = core_grid_layout(rect.width(), n);
    let cell_h = ((rect.height() - (rows as f32 - 1.0) * 8.0) / rows as f32).clamp(44.0, 86.0);
    draw_cores_exact(ui, rect, p, snap, hist, cell_h);
}

fn draw_cores_exact(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, cell_h: f32) {
    let n = hist.cpu_cores.len().max(snap.cpu_cores.len());
    if n == 0 || rect.height() < 30.0 || rect.width() < 80.0 {
        return;
    }
    let (cols, _, cell_w, _) = core_grid_layout(rect.width(), n);
    let gap = 8.0;
    let clip = rect.intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    for i in 0..n {
        let col = i % cols;
        let row = i / cols;
        let x = rect.left() + col as f32 * (cell_w + gap);
        let y = rect.top() + row as f32 * (cell_h + gap);
        if y + 24.0 > rect.bottom() {
            break;
        }
        let cur = snap
            .cpu_cores
            .get(i)
            .copied()
            .or_else(|| hist.cpu_cores.get(i).and_then(|v| v.last().copied()))
            .unwrap_or(0.0);
        let label = common::truncate(ui, &format!("ЦП {}", i + 1), &f_reg(11.0), cell_w - 34.0);
        painter.text(pos2(x + 1.0, y + 9.0), Align2::LEFT_CENTER, label, f_reg(11.0), p.text_tertiary);
        painter.text(pos2(x + cell_w - 1.0, y + 9.0), Align2::RIGHT_CENTER, fmt_pct(cur), f_reg(11.0), p.text_secondary);
        let g = Rect::from_min_max(pos2(x, y + 20.0), pos2(x + cell_w, y + cell_h));
        if g.height() < 10.0 {
            continue;
        }
        let vals: &[f32] = hist.cpu_cores.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        widgets::draw_chart(
            &painter,
            g,
            p,
            vals,
            100.0,
            p.cpu,
            ChartOpts { frame: true, grid: true, area: true, right_align: true, stroke_w: 1.2, fill_alpha: 28 },
        );
    }
}

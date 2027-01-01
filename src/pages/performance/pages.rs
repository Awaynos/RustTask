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

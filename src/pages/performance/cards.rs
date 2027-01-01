use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::fmt::{fmt_gb, fmt_gb_value, fmt_mhz, fmt_pct, fmt_rate_disk, fmt_rate_net};
use crate::model::{History, Snapshot};
use crate::theme::{f_reg, f_semi, Palette};
use crate::widgets;

use super::common;
use super::PerfSel;
use super::PerfState;

const CARD_H: f32 = 64.0;
const GAP: f32 = 8.0;

struct Card {
    sel: PerfSel,
    title: String,
    value: String,
    color: Color32,
    values: Vec<f32>,
    max: f32,
}

fn auto_max(values: &[f32]) -> f32 {
    let mx = values.iter().copied().fold(0.0f32, f32::max);
    (mx * 1.15).max(1.0)
}

fn build_cards(snap: &Snapshot, hist: &History, p: &Palette) -> Vec<Card> {
    let mut out = Vec::new();
    out.push(Card {
        sel: PerfSel::Cpu,
        title: "ЦП".into(),
        value: format!("{} {}", fmt_pct(snap.cpu_total), fmt_mhz(snap.cpu_freq_mhz)),
        color: p.cpu,
        values: hist.cpu_total.clone(),
        max: 100.0,
    });
    let mem_vals: Vec<f32> = hist.mem_used.iter().map(|&b| fmt_gb_value(b) as f32).collect();
    let mem_max = fmt_gb_value(snap.mem_total).max(1.0) as f32;
    out.push(Card {
        sel: PerfSel::Mem,
        title: "Память".into(),
        value: format!("{} / {} ({})", fmt_gb(snap.mem_used), fmt_gb(snap.mem_total), fmt_pct(snap.mem_pct())),
        color: p.mem,
        values: mem_vals,
        max: mem_max,
    });
    for (i, d) in snap.disks.iter().enumerate() {
        let r = hist.disk_r.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let w = hist.disk_w.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let n = r.len().max(w.len());
        let mut vals = Vec::with_capacity(n);
        for k in 0..n {
            let rb = r.get(k).copied().unwrap_or(0);
            let wb = w.get(k).copied().unwrap_or(0);
            vals.push(rb.saturating_add(wb) as f32 / 1_048_576.0);
        }
        let max = auto_max(&vals);
        out.push(Card {
            sel: PerfSel::Disk(i),
            title: d.title_ru(),
            value: fmt_rate_disk(d.read_bps.saturating_add(d.write_bps)),
            color: p.disk,
            values: vals,
            max,
        });
    }
    for (i, n) in snap.nets.iter().enumerate() {
        let rx = hist.net_rx.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let tx = hist.net_tx.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let len = rx.len().max(tx.len());
        let mut vals = Vec::with_capacity(len);
        for k in 0..len {
            let a = rx.get(k).copied().unwrap_or(0.0);
            let b = tx.get(k).copied().unwrap_or(0.0);
            vals.push(((a + b) * 8.0 / 1_000_000.0) as f32);
        }
        let max = auto_max(&vals);
        let title = if n.name.trim().is_empty() { format!("Сеть {}", i + 1) } else { n.name.clone() };
        out.push(Card {
            sel: PerfSel::Net(i),
            title,
            value: fmt_rate_net(n.rx_bps + n.tx_bps),
            color: p.net,
            values: vals,
            max,
        });
    }
    for (i, g) in snap.gpus.iter().enumerate() {
        let vals = hist.gpu_usage.get(i).cloned().unwrap_or_default();
        let value = g.usage.map(fmt_pct).unwrap_or_else(|| "—".to_string());
        out.push(Card {
            sel: PerfSel::Gpu(i),
            title: g.title_ru(),
            value,
            color: p.gpu,
            values: vals,
            max: 100.0,
        });
    }
    out
}

pub fn draw(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, st: &mut PerfState) -> PerfSel {
    let cards = build_cards(snap, hist, p);
    let n = cards.len() as f32;
    let content_h = n * CARD_H + (n - 1.0).max(0.0) * GAP;
    common::apply_wheel(ui, rect, &mut st.scroll, content_h, rect.height());
    let max_scroll = (content_h - rect.height()).max(0.0);
    st.scroll = st.scroll.clamp(0.0, max_scroll);

    let mut selected = st.selected;
    let clip = rect.intersect(ui.clip_rect());
    for (i, card) in cards.iter().enumerate() {
        let y = rect.top() + i as f32 * (CARD_H + GAP) - st.scroll;
        let r = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), CARD_H));
        let hit = r.intersect(rect);
        if hit.height() <= 1.0 {
            continue;
        }
        let id = ui.id().with(("perf_card", i));
        let resp = ui.interact(hit, id, Sense::click());
        let is_sel = card.sel == selected;
        let hovered = resp.hovered();
        let painter = ui.painter().with_clip_rect(clip);
        let bg = if is_sel {
            p.bg_card_selected
        } else if hovered {
            p.bg_card_hover
        } else {
            p.bg_card
        };
        painter.rect_filled(r, CornerRadius::same(6), bg);
        let border = if is_sel { p.border_strong } else { p.border };
        painter.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0_f32, border), StrokeKind::Inside);
        if is_sel {
            let bar = Rect::from_min_size(pos2(r.left(), r.center().y - 12.0), vec2(3.0, 24.0));
            painter.rect_filled(bar, CornerRadius::same(2), p.accent);
        }
        let spark = Rect::from_min_size(pos2(r.left() + 10.0, r.center().y - 20.0), vec2(56.0, 40.0));
        widgets::draw_sparkline(&painter, spark, p, card.color, &card.values, card.max);

        let tx = r.left() + 74.0;
        let tw = (r.right() - tx - 8.0).max(0.0);
        let title = common::truncate(ui, &card.title, &f_semi(13.0), tw);
        painter.text(pos2(tx, r.center().y - 9.0), Align2::LEFT_CENTER, title, f_semi(13.0), p.text);
        let value = common::truncate(ui, &card.value, &f_reg(11.5), tw);
        painter.text(pos2(tx, r.center().y + 9.0), Align2::LEFT_CENTER, value, f_reg(11.5), p.text_secondary);

        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            selected = card.sel;
        }
    }
    let track = Rect::from_min_max(pos2(rect.right() - 4.0, rect.top()), pos2(rect.right() + 4.0, rect.bottom()));
    common::scrollbar(ui, p, track, st.scroll, content_h, rect.height());
    selected
}

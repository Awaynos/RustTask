use egui::{pos2, Align2, Rect, Ui};

use crate::theme::{f_reg, Palette};

use super::common;

pub fn draw_grid(ui: &Ui, rect: Rect, p: &Palette, items: &[(&str, String)], cell_h: f32) -> f32 {
    if items.is_empty() || rect.width() < 40.0 {
        return 0.0;
    }
    let gutter = 12.0;
    let col0_w = ((rect.width() - gutter) * 0.56).max(0.0);
    let col1_w = (rect.width() - gutter - col0_w).max(0.0);
    let clip = rect.intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    let mut y = rect.top();
    let mut i = 0usize;
    while i < items.len() {
        if y >= rect.bottom() {
            break;
        }
        if is_long_value(&items[i].1) {
            let (key, value) = &items[i];
            let k = common::truncate(ui, key, &f_reg(11.5), rect.width());
            painter.text(pos2(rect.left(), y + 2.0), Align2::LEFT_TOP, k, f_reg(11.5), p.text_tertiary);
            let v = common::truncate(ui, value, &f_reg(13.0), rect.width());
            painter.text(pos2(rect.left(), y + 17.0), Align2::LEFT_TOP, v, f_reg(13.0), p.text);
            y += cell_h;
            i += 1;
            continue;
        }
        let paired = i + 1 < items.len() && !is_long_value(&items[i + 1].1);
        for (col, idx) in [(0usize, i), (1usize, if paired { i + 1 } else { usize::MAX })] {
            if idx == usize::MAX || idx >= items.len() {
                continue;
            }
            let (key, value) = &items[idx];
            let x = if col == 0 { rect.left() } else { rect.left() + col0_w + gutter };
            let w = if col == 0 { col0_w } else { col1_w };
            let k = common::truncate(ui, key, &f_reg(11.5), w);
            painter.text(pos2(x, y + 2.0), Align2::LEFT_TOP, k, f_reg(11.5), p.text_tertiary);
            let v = common::truncate(ui, value, &f_reg(14.0), w);
            painter.text(pos2(x, y + 17.0), Align2::LEFT_TOP, v, f_reg(14.0), p.text);
        }
        y += cell_h;
        i += if paired { 2 } else { 1 };
    }
    y - rect.top()
}

fn is_long_value(value: &str) -> bool {
    value.chars().count() > 28
}

pub fn draw_list(ui: &Ui, rect: Rect, p: &Palette, items: &[(&str, String)], cell_h: f32) -> f32 {
    if items.is_empty() || rect.width() < 40.0 {
        return 0.0;
    }
    let clip = rect.intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    let mut drawn = 0usize;
    for (i, (key, value)) in items.iter().enumerate() {
        let y = rect.top() + i as f32 * cell_h;
        if y >= rect.bottom() {
            break;
        }
        let w = rect.width().max(0.0);
        let k = common::truncate(ui, key, &f_reg(11.5), w);
        painter.text(pos2(rect.left(), y + 2.0), Align2::LEFT_TOP, k, f_reg(11.5), p.text_tertiary);
        let v = common::truncate(ui, value, &f_reg(14.0), w);
        painter.text(pos2(rect.left(), y + 17.0), Align2::LEFT_TOP, v, f_reg(14.0), p.text);
        drawn += 1;
    }
    drawn as f32 * cell_h
}

pub fn draw_divider(ui: &Ui, p: &Palette, x: f32, top: f32, bottom: f32) {
    ui.painter().vline(x, top..=bottom, egui::Stroke::new(1.0_f32, p.divider));
}

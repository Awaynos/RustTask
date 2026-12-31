use std::sync::Arc;

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Galley, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::theme::{f_reg, f_semi, Palette};
use crate::widgets::{self, ChartOpts, Icon};

pub const PAD: f32 = 24.0;
pub const ROW1_H: f32 = 44.0;
pub const ROW2_H: f32 = 38.0;

pub fn text_w(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE).size().x
}

pub fn truncate(ui: &Ui, text: &str, font: &FontId, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    if text_w(ui, text, font) <= max_w {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut s: String = chars[..mid].iter().collect();
        s.push('…');
        if text_w(ui, &s, font) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut s: String = chars[..lo].iter().collect();
    s.push('…');
    s
}

pub fn wrap_colored(ui: &Ui, text: &str, font: &FontId, color: Color32, wrap_w: f32) -> Arc<Galley> {
    ui.painter().layout(text.to_owned(), font.clone(), color, wrap_w)
}

pub fn btn_w(ui: &Ui, label: &str) -> f32 {
    text_w(ui, label, &f_reg(13.0)) + 40.0
}

pub fn btn_w_plain(ui: &Ui, label: &str) -> f32 {
    text_w(ui, label, &f_reg(13.0)) + 28.0
}

pub fn draw_title(ui: &Ui, rect: Rect, p: &Palette, title: &str) {
    let max_w = (rect.width() - PAD * 2.0 - 320.0).max(160.0);
    let t = truncate(ui, title, &f_semi(20.0), max_w);
    ui.painter().text(pos2(rect.left() + PAD, rect.top() + ROW1_H / 2.0), Align2::LEFT_CENTER, t, f_semi(20.0), p.text);
}

pub fn search_rect(rect: Rect, width: f32) -> Rect {
    let max_w = (rect.width() - PAD * 2.0 - 200.0).max(160.0);
    let w = width.min(max_w);
    Rect::from_min_size(pos2(rect.right() - PAD - w, rect.top() + (ROW1_H - 30.0) / 2.0), vec2(w, 30.0))
}

pub fn search_box(
    ui: &mut Ui,
    rect: Rect,
    text: &mut String,
    hint: &str,
    p: &Palette,
    id_salt: &str,
    focus: &mut bool,
) -> bool {
    {
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(6), p.bg_input);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, p.border), StrokeKind::Inside);
    }
    let inner = Rect::from_min_max(pos2(rect.left() + 30.0, rect.top() + 1.0), pos2(rect.right() - 8.0, rect.bottom() - 1.0));
    let edit_id = egui::Id::new(("page_search", id_salt));
    let mut changed = false;
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.visuals_mut().override_text_color = Some(p.text);
            let resp = ui.add(
                egui::TextEdit::singleline(text)
                    .id(edit_id)
                    .frame(egui::Frame::NONE)
                    .hint_text(hint)
                    .font(f_reg(13.0))
                    .text_color(p.text)
                    .desired_width(inner.width())
                    .margin(egui::Margin::same(0))
                    .vertical_align(egui::Align::Center),
            );
            if *focus {
                resp.request_focus();
                *focus = false;
            }
            changed = resp.changed();
        },
    );
    widgets::draw_icon(ui.painter(), Icon::Search, pos2(rect.left() + 17.0, rect.center().y), 14.0, p.text_tertiary, 1.5);
    changed
}

pub fn cell_text(ui: &Ui, painter: &Painter, rect: Rect, text: &str, font: &FontId, color: Color32) {
    let t = truncate(ui, text, font, rect.width());
    painter.text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, t, font.clone(), color);
}

pub fn cell_text_right(ui: &Ui, painter: &Painter, rect: Rect, text: &str, font: &FontId, color: Color32) {
    let t = truncate(ui, text, font, rect.width());
    painter.text(pos2(rect.right(), rect.center().y), Align2::RIGHT_CENTER, t, font.clone(), color);
}

pub struct RightButtons {
    x: f32,
    cy: f32,
}

impl RightButtons {
    pub fn new(rect: Rect) -> Self {
        Self { x: rect.right() - PAD, cy: rect.top() + ROW1_H + ROW2_H / 2.0 }
    }

    pub fn next(&mut self, w: f32) -> Rect {
        self.x -= w;
        let r = Rect::from_min_size(pos2(self.x, self.cy - 14.0), vec2(w, 28.0));
        self.x -= 8.0;
        r
    }

    pub fn remaining(&self) -> f32 {
        self.x - PAD
    }
}

pub fn header_bg(painter: &Painter, rect: Rect, p: &Palette) {
    painter.rect_filled(rect, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, p.bg_header);
    painter.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0_f32, p.divider));
}

pub fn sort_header(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    active: bool,
    desc: bool,
    align_right: bool,
    p: &Palette,
) -> bool {
    let id = ui.id().with(("th", label, rect.left().to_bits()));
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect.shrink2(vec2(2.0, 4.0)), CornerRadius::same(4), p.bg_row_hover);
    }
    let color = if active || hovered { p.text } else { p.text_secondary };
    let font = if active { f_semi(12.0) } else { f_reg(12.0) };
    let arrow_w = if active { 13.0 } else { 1.0 };
    let text_area = Rect::from_min_max(rect.min, pos2(rect.max.x - arrow_w, rect.max.y));
    if align_right {
        cell_text_right(ui, ui.painter(), text_area, label, &font, color);
    } else {
        cell_text(ui, ui.painter(), text_area, label, &font, color);
    }
    if active {
        let cx = rect.right() - 7.0;
        let cy = rect.center().y;
        let pts = if desc {
            vec![pos2(cx - 3.6, cy - 2.0), pos2(cx + 3.6, cy - 2.0), pos2(cx, cy + 3.0)]
        } else {
            vec![pos2(cx - 3.6, cy + 2.0), pos2(cx + 3.6, cy + 2.0), pos2(cx, cy - 3.0)]
        };
        ui.painter().add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn wheel_delta(ui: &Ui, rect: Rect) -> f32 {
    if !ui.is_enabled() {
        return 0.0;
    }
    let hovered = ui.ctx().pointer_hover_pos().map_or(false, |q| rect.contains(q));
    if hovered {
        ui.input(|i| i.smooth_scroll_delta.y)
    } else {
        0.0
    }
}

pub fn apply_wheel(ui: &Ui, rect: Rect, offset: &mut f32, content_h: f32, view_h: f32) -> bool {
    let d = wheel_delta(ui, rect);
    if d == 0.0 {
        return false;
    }
    let max = (content_h - view_h).max(0.0);
    let next = (*offset - d).clamp(0.0, max);
    let changed = (next - *offset).abs() > 0.001;
    *offset = next;
    changed
}

pub fn scrollbar(ui: &Ui, p: &Palette, track: Rect, offset: f32, content_h: f32, view_h: f32) {
    if content_h <= view_h + 0.5 || track.height() <= 4.0 {
        return;
    }
    let track_h = track.height();
    let thumb_h = (view_h / content_h * track_h).max(24.0).min(track_h);
    let max_off = (content_h - view_h).max(1.0);
    let t = (offset / max_off).clamp(0.0, 1.0);
    let y = track.top() + t * (track_h - thumb_h);
    let r = Rect::from_min_max(pos2(track.right() - 6.0, y), pos2(track.right(), y + thumb_h));
    ui.painter().rect_filled(r, CornerRadius::same(3), p.scroll_thumb);
}

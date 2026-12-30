use super::{draw_icon, trunc_galley, Icon};
use crate::theme::{f_reg, with_alpha, Palette};
use egui::{pos2, vec2, Color32, CornerRadius, CursorIcon, Id, Key, Order, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};

pub struct MenuEntry<'a> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    pub enabled: bool,
    pub danger: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuResult {
    pub picked: Option<usize>,
    pub dismissed: bool,
}

pub fn menu_frame(painter: &Painter, rect: Rect, p: &Palette) {
    let shadow = Rect::from_min_max(rect.min + vec2(-1.0, 2.0), rect.max + vec2(1.0, 5.0));
    painter.rect_filled(shadow, CornerRadius::same(9), p.shadow);
    painter.rect_filled(rect, CornerRadius::same(8), p.bg_card);
    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, p.border_strong), StrokeKind::Inside);
}

pub fn menu_item(ui: &mut Ui, rect: Rect, label: &str, icon: Option<Icon>, p: &Palette, enabled: bool, danger: bool) -> bool {
    let id = ui.id().with(("widgets.menu_item", label, rect.left().to_bits(), rect.top().to_bits()));
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(4), p.bg_row_hover);
    }
    let fg = if !enabled {
        p.text_disabled
    } else if danger {
        p.danger
    } else {
        p.text
    };
    let painter = ui.painter();
    let text_x = if let Some(ic) = icon {
        draw_icon(painter, ic, Pos2::new(rect.left() + 16.0, rect.center().y), 15.0, fg, 1.5);
        rect.left() + 34.0
    } else {
        rect.left() + 14.0
    };
    let avail = (rect.right() - 10.0 - text_x).max(0.0);
    let galley = trunc_galley(painter, label, f_reg(13.0), fg, avail);
    let ty = rect.center().y - galley.size().y * 0.5;
    painter.galley(Pos2::new(text_x, ty), galley, fg);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

pub fn popup_menu(ctx: &egui::Context, id_salt: &str, pos: Pos2, clamp: Rect, p: &Palette, items: &[MenuEntry<'_>]) -> MenuResult {
    if items.is_empty() {
        return MenuResult { picked: None, dismissed: true };
    }
    let w = 252.0_f32;
    let row_h = 30.0_f32;
    let pad = 4.0_f32;
    let h = items.len() as f32 * row_h + pad * 2.0;
    let max_x = (clamp.right() - w - 4.0).max(clamp.left() + 4.0);
    let max_y = (clamp.bottom() - h - 4.0).max(clamp.top() + 4.0);
    let x = pos.x.min(max_x).max(clamp.left() + 4.0);
    let y = pos.y.min(max_y).max(clamp.top() + 4.0);
    let menu_rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
    let mut picked = None;
    egui::Area::new(Id::new(("tm_popup_menu", id_salt)))
        .order(Order::Foreground)
        .fixed_pos(menu_rect.min)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (rect, _) = ui.allocate_exact_size(menu_rect.size(), Sense::hover());
            menu_frame(ui.painter(), rect, p);
            for (i, item) in items.iter().enumerate() {
                let r = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + pad + i as f32 * row_h), vec2(w - 8.0, row_h));
                if menu_item(ui, r, item.label, item.icon, p, item.enabled, item.danger) {
                    picked = Some(i);
                }
            }
        });
    let mut dismissed = false;
    if picked.is_none() {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            dismissed = true;
        }
        if ctx.input(|i| i.pointer.any_pressed()) {
            let ptr = ctx.input(|i| i.pointer.latest_pos().or(i.pointer.press_origin()));
            if !ptr.is_some_and(|pp| menu_rect.contains(pp)) {
                dismissed = true;
            }
        }
    }
    MenuResult { picked, dismissed }
}

pub fn draw_pill(painter: &Painter, rect: Rect, p: &Palette, text: &str, fg: Color32) {
    let bg = with_alpha(fg, if p.dark { 36 } else { 26 });
    let radius = CornerRadius::same((rect.height() * 0.5).round().clamp(2.0, 12.0) as u8);
    painter.rect_filled(rect, radius, bg);
    let galley = trunc_galley(painter, text, f_reg(11.5), fg, (rect.width() - 16.0).max(0.0));
    let pos = pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5);
    painter.galley(pos, galley, fg);
}

pub fn draw_badge(painter: &Painter, center: Pos2, p: &Palette, text: &str, fg: Color32) -> Rect {
    let galley = painter.layout_no_wrap(text.to_owned(), f_reg(10.5), fg);
    let w = (galley.size().x + 10.0).max(galley.size().y + 4.0);
    let rect = Rect::from_center_size(center, vec2(w, galley.size().y + 4.0));
    let bg = with_alpha(fg, if p.dark { 40 } else { 28 });
    painter.rect_filled(rect, CornerRadius::same(6), bg);
    let pos = pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5);
    painter.galley(pos, galley, fg);
    rect
}

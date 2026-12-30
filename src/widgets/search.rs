use super::{draw_icon, Icon};
use crate::theme::{f_reg, Palette};
use egui::{Align, CornerRadius, CursorIcon, Frame, Id, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2};

pub fn search_field_id(id_salt: &str) -> Id {
    Id::new(id_salt).with(Id::new((id_salt, "edit")))
}

pub fn search_focused(ui: &Ui, id_salt: &str) -> bool {
    ui.memory(|m| m.has_focus(search_field_id(id_salt)))
}

pub fn search_box(ui: &mut Ui, rect: Rect, text: &mut String, hint: &str, p: &Palette, id_salt: &str) -> bool {
    search_box_focus(ui, rect, text, hint, p, id_salt, false)
}

pub fn search_box_focus(
    ui: &mut Ui,
    rect: Rect,
    text: &mut String,
    hint: &str,
    p: &Palette,
    id_salt: &str,
    want_focus: bool,
) -> bool {
    if rect.width() < 24.0 || rect.height() < 8.0 {
        return false;
    }
    let edit_id = search_field_id(id_salt);
    let radius = CornerRadius::same(6);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, p.bg_input);
    let mut changed = false;

    // клик по padding'у поля тоже фокусирует TextEdit
    let hit = ui.interact(rect, Id::new(id_salt).with("hit"), Sense::click());
    let show_clear = !text.is_empty();
    let clear_rect = Rect::from_center_size(Pos2::new(rect.right() - 18.0, rect.center().y), Vec2::splat(22.0));
    let mut clear_hovered = false;
    let mut clear_clicked = false;
    if show_clear {
        let cresp = ui.interact(clear_rect, Id::new(id_salt).with("clear"), Sense::click());
        clear_hovered = cresp.hovered();
        clear_clicked = cresp.clicked();
        if clear_hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if clear_clicked {
            text.clear();
            changed = true;
        }
    }

    let left = rect.left() + 32.0;
    let right = if show_clear { rect.right() - 32.0 } else { rect.right() - 10.0 };
    let inner = Rect::from_min_max(Pos2::new(left, rect.top() + 1.0), Pos2::new(right, rect.bottom() - 1.0));
    let mut focused = want_focus;
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt(id_salt)
            .global_scope(true)
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(Align::Center)),
        |ui| {
            ui.visuals_mut().override_text_color = Some(p.text);
            ui.visuals_mut().weak_text_color = Some(p.text_tertiary);
            let resp = ui.add(
                TextEdit::singleline(&mut *text)
                    .id_salt((id_salt, "edit"))
                    .frame(Frame::NONE)
                    .hint_text(hint)
                    .font(f_reg(13.0))
                    .text_color(p.text)
                    .desired_width(inner.width())
                    .margin(Margin::ZERO)
                    .vertical_align(Align::Center),
            );
            if resp.has_focus() {
                focused = true;
            }
            if want_focus {
                resp.request_focus();
            }
            if resp.changed() {
                changed = true;
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                changed = true;
            }
        },
    );

    // фокус запрашиваем после TextEdit, иначе он сам сбрасывает его как клик «мимо»
    if hit.clicked() || clear_clicked {
        ui.memory_mut(|m| m.request_focus(edit_id));
        focused = true;
    }
    let icon_col = if focused { p.text_secondary } else { p.text_tertiary };
    draw_icon(&painter, Icon::Search, Pos2::new(rect.left() + 16.0, rect.center().y), 14.0, icon_col, 1.5);
    if show_clear {
        if clear_hovered {
            painter.rect_filled(clear_rect, CornerRadius::same(4), p.bg_row_hover);
        }
        let col = if clear_hovered { p.text } else { p.text_tertiary };
        draw_icon(&painter, Icon::Close, clear_rect.center(), 10.0, col, 1.5);
    }
    let border = if focused { p.accent } else { p.border };
    painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    if focused {
        let line = Rect::from_min_max(Pos2::new(rect.left() + 6.0, rect.bottom() - 2.5), Pos2::new(rect.right() - 6.0, rect.bottom() - 0.5));
        painter.rect_filled(line, CornerRadius::same(1), p.accent);
    }
    changed
}

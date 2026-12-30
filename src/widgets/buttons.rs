use super::{draw_icon, trunc_galley, Icon};
use crate::theme::{f_reg, with_alpha, Palette};
use egui::{Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonStyle {
    Normal,
    Subtle,
    Primary,
    Danger,
}

pub fn button(ui: &mut Ui, rect: Rect, label: &str, icon: Option<Icon>, p: &Palette, style: ButtonStyle, enabled: bool) -> bool {
    button_ex(ui, rect, label, icon, p, style, enabled, false)
}

pub(crate) fn button_ex(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    icon: Option<Icon>,
    p: &Palette,
    style: ButtonStyle,
    enabled: bool,
    active: bool,
) -> bool {
    let id = ui.id().with(("widgets.button", label, rect.left().to_bits(), rect.top().to_bits()));
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    let pressed = enabled && resp.is_pointer_button_down_on();
    let (bg, fg, border, icon_color, border_on) = if !enabled {
        match style {
            ButtonStyle::Subtle => (Color32::TRANSPARENT, p.text_disabled, Color32::TRANSPARENT, p.text_disabled, false),
            ButtonStyle::Primary => (with_alpha(p.accent, 48), p.text_disabled, with_alpha(p.accent, 60), p.text_disabled, true),
            _ => (p.button_bg, p.text_disabled, p.button_border, p.text_disabled, true),
        }
    } else {
        match style {
            ButtonStyle::Primary => {
                let bg = if hovered { p.accent_hover } else { p.accent };
                (bg, p.accent_text, bg, p.accent_text, true)
            }
            ButtonStyle::Danger => {
                if hovered {
                    (p.danger, Color32::WHITE, p.danger, Color32::WHITE, true)
                } else {
                    (p.button_bg, p.danger, p.button_border, p.danger, true)
                }
            }
            ButtonStyle::Subtle => {
                let bg = if active {
                    p.accent_soft
                } else if hovered {
                    p.bg_row_hover
                } else {
                    Color32::TRANSPARENT
                };
                let fg = p.text;
                let ic = if active { p.accent } else { fg };
                (bg, fg, if active { p.accent } else { Color32::TRANSPARENT }, ic, active)
            }
            ButtonStyle::Normal => {
                if active {
                    let bg = if hovered { with_alpha(p.accent, 56) } else { p.accent_soft };
                    (bg, p.text, p.accent, p.accent, true)
                } else {
                    let bg = if hovered || pressed { p.button_hover } else { p.button_bg };
                    (bg, p.text, p.button_border, p.text, true)
                }
            }
        }
    };
    let radius = CornerRadius::same(5);
    let painter = ui.painter();
    if bg != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, bg);
    }
    if border_on && border != Color32::TRANSPARENT {
        painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, border), StrokeKind::Inside);
    }
    let font = f_reg(13.0);
    let icon_sz = 15.0_f32;
    let gap = 6.0_f32;
    let pad = 8.0_f32;
    let icon_extra = if icon.is_some() { icon_sz + gap } else { 0.0 };
    let avail_text = (rect.width() - pad * 2.0 - icon_extra).max(0.0);
    let galley = trunc_galley(painter, label, font, fg, avail_text);
    let text_w = galley.size().x.min(avail_text);
    let content_w = icon_extra + text_w;
    let start_x = rect.center().x - content_w * 0.5;
    if let Some(ic) = icon {
        let center = Pos2::new(start_x + icon_sz * 0.5, rect.center().y);
        draw_icon(painter, ic, center, icon_sz, icon_color, 1.5);
    }
    let text_x = start_x + icon_extra;
    let ty = rect.center().y - galley.size().y * 0.5;
    let clip = rect.shrink2(egui::vec2(2.0, 0.0));
    painter.with_clip_rect(clip.intersect(painter.clip_rect())).galley(Pos2::new(text_x, ty), galley, fg);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

pub fn icon_button(ui: &mut Ui, rect: Rect, icon: Icon, p: &Palette, active: bool, enabled: bool) -> bool {
    let id = ui.id().with(("widgets.icon", rect.left().to_bits(), rect.top().to_bits()));
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    let pressed = enabled && resp.is_pointer_button_down_on();
    let bg = if active {
        if hovered { with_alpha(p.accent, 56) } else { p.accent_soft }
    } else if hovered || pressed {
        p.bg_row_hover
    } else {
        Color32::TRANSPARENT
    };
    let radius = CornerRadius::same(5);
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, radius, bg);
    }
    let color = if !enabled {
        p.text_disabled
    } else if active {
        p.accent
    } else if hovered {
        p.text
    } else {
        p.text_secondary
    };
    let size = (rect.width().min(rect.height()) * 0.58).clamp(12.0, 22.0);
    draw_icon(ui.painter(), icon, rect.center(), size, color, 1.5);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

pub(crate) fn button_width(ui: &Ui, label: &str, icon: Option<Icon>) -> f32 {
    let g = ui.painter().layout_no_wrap(label.to_owned(), f_reg(13.0), Color32::WHITE);
    let extra = if icon.is_some() { 15.0 + 6.0 } else { 0.0 };
    (g.size().x + extra + 22.0).ceil().max(40.0)
}

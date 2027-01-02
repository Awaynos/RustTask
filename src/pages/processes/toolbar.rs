use super::{efficiency_action, end_task_action, selection_info, MenuKind, MenuState, ProcAction, ProcessesState, SelInfo};
use crate::model::Snapshot;
use crate::theme::Palette;
use crate::widgets::{button, button_ex, button_width, icon_button, popup_menu, ButtonStyle, Icon, MenuEntry};
use egui::{pos2, vec2, Rect, Ui};

pub fn show(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, st: &mut ProcessesState, sel: &SelInfo) -> Option<ProcAction> {
    let mut action = None;
    let h = 28.0_f32;
    let y0 = rect.top() + ((rect.height() - h) * 0.5).max(0.0);
    let gap = 6.0_f32;
    let mut x = rect.right();
    let run_label = "Запустить новую задачу";
    let end_label = "Завершить задачу";
    let eff_label = "Режим эффективности";
    let w_run = button_width(ui, run_label, Some(Icon::Plus));
    let w_end = button_width(ui, end_label, Some(Icon::Close));
    let w_eff = button_width(ui, eff_label, Some(Icon::Leaf));
    let total = w_run + w_end + w_eff + h + gap * 3.0;
    if rect.width() < total {
        return None;
    }
    let more_rect = Rect::from_min_size(pos2(x - h, y0), vec2(h, h));
    x -= h + gap;
    let menu_open = st.menu.as_ref().is_some_and(|m| m.kind == MenuKind::Toolbar);
    if icon_button(ui, more_rect, Icon::More, p, menu_open, true) {
        let pos = pos2(more_rect.right() - 252.0, more_rect.bottom() + 4.0);
        st.menu = Some(MenuState { kind: MenuKind::Toolbar, pos, target: st.selected.clone() });
    }
    let eff_rect = Rect::from_min_size(pos2(x - w_eff, y0), vec2(w_eff, h));
    x -= w_eff + gap;
    if button_ex(ui, eff_rect, eff_label, Some(Icon::Leaf), p, ButtonStyle::Normal, sel.can_eff, sel.eff_all_on) {
        if let Some(key) = st.selected.clone() {
            action = efficiency_action(snap, &key);
        }
    }
    let end_rect = Rect::from_min_size(pos2(x - w_end, y0), vec2(w_end, h));
    x -= w_end + gap;
    if button(ui, end_rect, end_label, Some(Icon::Close), p, ButtonStyle::Normal, sel.can_end) {
        if let Some(key) = st.selected.clone() {
            action = end_task_action(snap, &key);
        }
    }
    let run_rect = Rect::from_min_size(pos2(x - w_run, y0), vec2(w_run, h));
    if button(ui, run_rect, run_label, Some(Icon::Plus), p, ButtonStyle::Normal, true) {
        action = Some(ProcAction::RunNewTask);
    }
    action
}

pub fn show_menu(ui: &mut Ui, page_rect: Rect, p: &Palette, snap: &Snapshot, st: &mut ProcessesState) -> Option<ProcAction> {
    let menu = st.menu.take()?;
    let sel = selection_info(snap, menu.target.as_ref());
    let mut action = None;
    let res = match menu.kind {
        MenuKind::Toolbar => {
            let entries = [MenuEntry {
                label: "Открыть расположение файла",
                icon: Some(Icon::Folder),
                enabled: sel.exe.is_some(),
                danger: false,
            }];
            let res = popup_menu(ui.ctx(), "proc_toolbar_menu", menu.pos, page_rect, p, &entries);
            if res.picked == Some(0) {
                action = sel.exe.clone().map(ProcAction::OpenLocation);
            }
            res
        }
        MenuKind::Context => {
            let eff_label = if sel.eff_all_on { "Снять режим эффективности" } else { "Режим эффективности" };
            let entries = [
                MenuEntry { label: "Завершить задачу", icon: Some(Icon::Close), enabled: sel.can_end, danger: true },
                MenuEntry { label: eff_label, icon: Some(Icon::Leaf), enabled: sel.can_eff, danger: false },
                MenuEntry {
                    label: "Открыть расположение файла",
                    icon: Some(Icon::Folder),
                    enabled: sel.exe.is_some(),
                    danger: false,
                },
            ];
            let res = popup_menu(ui.ctx(), "proc_context_menu", menu.pos, page_rect, p, &entries);
            if let (Some(i), Some(key)) = (res.picked, menu.target.as_ref()) {
                action = match i {
                    0 => end_task_action(snap, key),
                    1 => efficiency_action(snap, key),
                    2 => sel.exe.clone().map(ProcAction::OpenLocation),
                    _ => None,
                };
            }
            res
        }
    };
    if res.picked.is_none() && !res.dismissed {
        st.menu = Some(menu);
    }
    action
}

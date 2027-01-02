mod rows;
mod table;
mod toolbar;

use crate::icons::IconCache;
use crate::model::{GroupKind, ProcInfo, Snapshot};
use crate::theme::{f_semi, Palette};
use egui::{pos2, Align2, Key, Pos2, Rect, Ui};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum ProcAction {
    RunNewTask,
    EndTask { pids: Vec<u32>, name: String },
    Efficiency { pids: Vec<u32>, on: bool },
    OpenLocation(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SortCol {
    #[default]
    Name,
    Status,
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum RowKey {
    Group(GroupKind),
    App(String),
    Proc(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKind {
    Toolbar,
    Context,
}

#[derive(Clone, Debug)]
pub(crate) struct MenuState {
    pub kind: MenuKind,
    pub pos: Pos2,
    pub target: Option<RowKey>,
}

pub struct ProcessesState {
    pub search: String,
    pub sort_col: SortCol,
    pub sort_desc: bool,
    pub expanded_groups: [bool; 3],
    pub expanded_apps: HashSet<String>,
    pub selected: Option<RowKey>,
    pub focus_search: bool,
    pub(crate) menu: Option<MenuState>,
}

impl Default for ProcessesState {
    fn default() -> Self {
        Self {
            search: String::new(),
            sort_col: SortCol::Name,
            sort_desc: false,
            expanded_groups: [true, true, true],
            expanded_apps: HashSet::new(),
            selected: None,
            focus_search: false,
            menu: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SelInfo {
    pub can_end: bool,
    pub can_eff: bool,
    pub eff_all_on: bool,
    pub exe: Option<String>,
}

fn eligible<'a>(snap: &'a Snapshot, key: &RowKey) -> Vec<&'a ProcInfo> {
    rows::resolve_key(snap, key).into_iter().filter(|p| !p.protected).collect()
}

pub(crate) fn selection_info(snap: &Snapshot, key: Option<&RowKey>) -> SelInfo {
    let Some(key) = key else {
        return SelInfo::default();
    };
    let list = eligible(snap, key);
    let can = !list.is_empty();
    let eff_all_on = can && list.iter().all(|p| p.efficiency);
    let exe = match key {
        RowKey::Proc(_) => list.first().and_then(|p| p.exe.clone()).filter(|e| !e.is_empty()),
        RowKey::App(_) => rows::resolve_key(snap, key)
            .iter()
            .find_map(|p| p.exe.as_ref().filter(|e| !e.is_empty()).cloned()),
        RowKey::Group(_) => None,
    };
    SelInfo { can_end: can, can_eff: can, eff_all_on, exe }
}

pub(crate) fn end_task_action(snap: &Snapshot, key: &RowKey) -> Option<ProcAction> {
    let all = rows::resolve_key(snap, key);
    let pids: Vec<u32> = all.iter().filter(|p| !p.protected).map(|p| p.pid).collect();
    if pids.is_empty() {
        return None;
    }
    let name = match key {
        RowKey::Group(kind) => format!("{} ({})", kind.title_ru(), pids.len()),
        RowKey::App(k) => all
            .iter()
            .find(|p| !p.display.is_empty())
            .map(|p| p.display.clone())
            .unwrap_or_else(|| k.clone()),
        RowKey::Proc(_) => all.first().map(|p| rows::proc_display(p).to_string()).unwrap_or_default(),
    };
    Some(ProcAction::EndTask { pids, name })
}

pub(crate) fn efficiency_action(snap: &Snapshot, key: &RowKey) -> Option<ProcAction> {
    let list = eligible(snap, key);
    if list.is_empty() {
        return None;
    }
    let all_on = list.iter().all(|p| p.efficiency);
    Some(ProcAction::Efficiency { pids: list.iter().map(|p| p.pid).collect(), on: !all_on })
}

pub fn show(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, st: &mut ProcessesState, icons: &mut IconCache) -> Option<ProcAction> {
    if rect.width() < 80.0 || rect.height() < 80.0 {
        return None;
    }
    let mut action: Option<ProcAction> = None;
    let title_cy = rect.top() + 24.0;
    let toolbar_rect = Rect::from_min_max(pos2(rect.left() + 16.0, rect.top() + 48.0), pos2(rect.right() - 12.0, rect.top() + 86.0));
    let header_rect = Rect::from_min_max(pos2(rect.left(), rect.top() + 86.0), pos2(rect.right(), rect.top() + 86.0 + table::HEADER_H));
    let table_rect = Rect::from_min_max(pos2(rect.left(), header_rect.bottom()), pos2(rect.right(), rect.bottom()));

    ui.painter().text(pos2(rect.left() + 20.0, title_cy), Align2::LEFT_CENTER, "Процессы", f_semi(20.0), p.text);
    let search_rect = Rect::from_min_max(pos2(rect.right() - 8.0 - 340.0, title_cy - 15.0), pos2(rect.right() - 8.0, title_cy + 15.0));
    let want_focus = st.focus_search;
    st.focus_search = false;
    crate::widgets::search_box_focus(ui, search_rect, &mut st.search, "Поиск по имени, издателю или PID", p, "proc_search", want_focus);
    let search_focused = crate::widgets::search_focused(ui, "proc_search");

    if let Some(key) = &st.selected {
        if !rows::key_exists(snap, key) {
            st.selected = None;
        }
    }

    // если поверх страницы открыт чужой foreground-слой (модалка), горячие клавиши не перехватываем
    let covered = st.menu.is_none() && ui.ctx().layer_id_at(rect.center()).is_some_and(|l| l != ui.layer_id());
    if !search_focused && !covered {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            if st.menu.is_some() {
                st.menu = None;
            } else {
                st.selected = None;
            }
        }
        if ui.input(|i| i.key_pressed(Key::Delete)) && st.menu.is_none() {
            if let Some(key) = st.selected.clone() {
                action = end_task_action(snap, &key);
            }
        }
    }

    let list = rows::build_rows(snap, st);
    let sel = selection_info(snap, st.selected.as_ref());
    if let Some(a) = toolbar::show(ui, toolbar_rect, p, snap, st, &sel) {
        action = Some(a);
    }
    table::header(ui, header_rect, p, snap, st);
    if table_rect.height() > 1.0 {
        table::body(ui, table_rect, p, snap, st, icons, &list);
    }
    if let Some(a) = toolbar::show_menu(ui, rect, p, snap, st) {
        action = Some(a);
    }
    action
}

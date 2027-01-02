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

use egui::{pos2, Rect, Ui};

use crate::model::{History, Snapshot};
use crate::theme::Palette;

pub mod cards;
pub mod common;
pub mod cpu;
pub mod pages;
pub mod stats;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PerfSel {
    #[default]
    Cpu,
    Mem,
    Disk(usize),
    Net(usize),
    Gpu(usize),
}

#[derive(Clone, Debug, Default)]
pub struct PerfState {
    pub selected: PerfSel,
    pub scroll: f32,
    pub detail_scroll: f32,
}

impl PerfState {
    fn fix(&mut self, snap: &Snapshot) {
        let bad = match self.selected {
            PerfSel::Disk(i) => i >= snap.disks.len(),
            PerfSel::Net(i) => i >= snap.nets.len(),
            PerfSel::Gpu(i) => i >= snap.gpus.len(),
            _ => false,
        };
        if bad {
            self.selected = PerfSel::Cpu;
        }
    }
}

pub fn show(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, hist: &History, st: &mut PerfState) {
    st.fix(snap);
    common::draw_title(ui, rect, p, "Производительность");
    let content = Rect::from_min_max(
        pos2(rect.left() + common::PAD, rect.top() + common::ROW1_H + 2.0),
        pos2(rect.right() - common::PAD, rect.bottom() - 18.0),
    );
    let cards_w = 250.0;
    let left = Rect::from_min_max(content.min, pos2(content.left() + cards_w, content.bottom()));
    let right = Rect::from_min_max(pos2(left.right() + 20.0, content.top()), content.max);
    let sel = cards::draw(ui, left, p, snap, hist, st);
    st.selected = sel;
    match sel {
        PerfSel::Cpu => cpu::draw(ui, right, p, snap, hist, &mut st.detail_scroll),
        PerfSel::Mem => pages::mem(ui, right, p, snap, hist),
        PerfSel::Disk(i) => pages::disk(ui, right, p, snap, hist, i),
        PerfSel::Net(i) => pages::net(ui, right, p, snap, hist, i),
        PerfSel::Gpu(i) => pages::gpu(ui, right, p, snap, hist, i),
    }
}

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

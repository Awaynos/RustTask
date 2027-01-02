use super::rows::{self, Row};
use super::{MenuKind, MenuState, ProcessesState, SortCol};
use crate::fmt::{fmt_bytes, fmt_pct, fmt_pct1, fmt_rate_disk, fmt_rate_net};
use crate::icons::IconCache;
use crate::model::{ProcInfo, Snapshot};
use crate::theme::{f_reg, f_semi, mix_color, Palette};
use crate::widgets::{draw_icon, trunc_galley, Icon};
use egui::{pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui};

pub const ROW_H: f32 = 36.0;
pub const HEADER_H: f32 = 34.0;

const W_STATUS: f32 = 92.0;
const W_CPU: f32 = 64.0;
const W_MEM: f32 = 92.0;
const W_DISK: f32 = 82.0;
const W_NET: f32 = 68.0;
const W_GPU: f32 = 86.0;
const PAD_R: f32 = 11.0;
const GUTTER: f32 = 8.0;

#[derive(Clone, Copy)]
struct Cols {
    left: f32,
    status_x: f32,
    cpu_x: f32,
    mem_x: f32,
    disk_x: f32,
    net_x: f32,
    gpu_x: f32,
}

impl Cols {
    fn new(left: f32, right: f32) -> Self {
        let num_w = W_STATUS + W_CPU + W_MEM + W_DISK + W_NET + W_GPU;
        let status_x = left + (right - num_w - left).max(160.0);
        let (cpu_x, mem_x, disk_x, net_x) = (
            status_x + W_STATUS,
            status_x + W_STATUS + W_CPU,
            status_x + W_STATUS + W_CPU + W_MEM,
            status_x + W_STATUS + W_CPU + W_MEM + W_DISK,
        );
        Self { left, status_x, cpu_x, mem_x, disk_x, net_x, gpu_x: net_x + W_NET }
    }

    fn cell(&self, r: Rect, x: f32, w: f32) -> Rect {
        Rect::from_min_max(pos2(x, r.top()), pos2(x + w, r.bottom()))
    }
    fn name(&self, r: Rect) -> Rect {
        Rect::from_min_max(pos2(self.left, r.top()), pos2(self.status_x, r.bottom()))
    }
    fn status(&self, r: Rect) -> Rect {
        self.cell(r, self.status_x, W_STATUS)
    }
    fn cpu(&self, r: Rect) -> Rect {
        self.cell(r, self.cpu_x, W_CPU)
    }
    fn mem(&self, r: Rect) -> Rect {
        self.cell(r, self.mem_x, W_MEM)
    }
    fn disk(&self, r: Rect) -> Rect {
        self.cell(r, self.disk_x, W_DISK)
    }
    fn net(&self, r: Rect) -> Rect {
        self.cell(r, self.net_x, W_NET)
    }
    fn gpu(&self, r: Rect) -> Rect {
        self.cell(r, self.gpu_x, W_GPU)
    }
}

fn apply_sort(st: &mut ProcessesState, col: SortCol) {
    if st.sort_col == col {
        st.sort_desc = !st.sort_desc;
    } else {
        st.sort_col = col;
        st.sort_desc = matches!(col, SortCol::Name | SortCol::Status);
    }
}

fn draw_sort_arrow(painter: &Painter, x: f32, y: f32, desc: bool, color: Color32) {
    draw_icon(painter, if desc { Icon::Up } else { Icon::Down }, pos2(x, y), 10.0, color, 1.7);
}

fn head_hover(ui: &mut Ui, painter: &Painter, rect: Rect, id: impl std::hash::Hash, p: &Palette) -> bool {
    let resp = ui.interact(rect, ui.id().with(("proc_hdr", id)), Sense::click());
    if resp.hovered() {
        painter.rect_filled(rect.shrink2(vec2(2.0, 3.0)), CornerRadius::same(4), p.bg_row_hover);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn header(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, st: &mut ProcessesState) {
    let cols = Cols::new(rect.left(), rect.right());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, p.bg_header);
    painter.line_segment([pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.right(), rect.bottom() - 0.5)], Stroke::new(1.0_f32, p.divider));

    let name_rect = cols.name(rect);
    if head_hover(ui, &painter, name_rect, "name", p) {
        apply_sort(st, SortCol::Name);
    }
    let ng = painter.layout_no_wrap("Имя".to_owned(), f_reg(12.5), p.text_secondary);
    let (nx, nw) = (cols.left + 20.0, ng.size().x);
    painter.galley(pos2(nx, rect.center().y - ng.size().y * 0.5), ng, p.text_secondary);
    if st.sort_col == SortCol::Name {
        draw_sort_arrow(&painter, nx + nw + 9.0, rect.center().y, st.sort_desc, p.text_secondary);
    }

    let st_rect = cols.status(rect);
    if head_hover(ui, &painter, st_rect, "status", p) {
        apply_sort(st, SortCol::Status);
    }
    let sg = trunc_galley(&painter, "Состояние", f_reg(12.5), p.text_secondary, st_rect.width() - 20.0);
    let (sx, sw) = (st_rect.left() + 8.0, sg.size().x);
    painter.galley(pos2(sx, rect.center().y - sg.size().y * 0.5), sg, p.text_secondary);
    if st.sort_col == SortCol::Status {
        draw_sort_arrow(&painter, sx + sw + 8.0, rect.center().y, st.sort_desc, p.text_secondary);
    }

    let gpu_val = if snap.gpus.is_empty() { "—".to_string() } else { fmt_pct(snap.gpu_usage_max()) };
    let cells: [(SortCol, Rect, String, &str); 5] = [
        (SortCol::Cpu, cols.cpu(rect), fmt_pct(snap.cpu_total), "ЦП"),
        (SortCol::Memory, cols.mem(rect), fmt_pct(snap.mem_pct()), "Память"),
        (SortCol::Disk, cols.disk(rect), fmt_rate_disk(snap.disk_total_bps()), "Диск"),
        (SortCol::Network, cols.net(rect), fmt_rate_net(snap.net_total_bps()), "Сеть"),
        (SortCol::Gpu, cols.gpu(rect), gpu_val, "Графический процессор"),
    ];
    for (col, cell, value, label) in cells {
        if head_hover(ui, &painter, cell, col as u8, p) {
            apply_sort(st, col);
        }
        let right = cell.right() - PAD_R;
        let avail = (cell.width() - PAD_R - 3.0).max(0.0);
        let mut size = 13.0_f32;
        let mut vg = painter.layout_no_wrap(value.clone(), f_semi(size), p.text);
        if vg.size().x > avail && vg.size().x > 0.0 {
            size = (size * avail / vg.size().x).max(9.0);
            vg = painter.layout_no_wrap(value, f_semi(size), p.text);
        }
        let vcy = cell.top() + 11.5;
        painter.galley(pos2(right - vg.size().x, vcy - vg.size().y * 0.5), vg, p.text);
        let lg = trunc_galley(&painter, label, f_reg(10.5), p.text_tertiary, avail);
        let (lw, lcy) = (lg.size().x, cell.top() + 24.5);
        painter.galley(pos2(right - lw, lcy - lg.size().y * 0.5), lg, p.text_tertiary);
        if st.sort_col == col {
            draw_sort_arrow(&painter, right - lw - 8.0, lcy, st.sort_desc, p.text_secondary);
        }
    }
}

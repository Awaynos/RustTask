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
// шире 86, иначе подпись «Графический процессор» не влезает в шапку
const W_GPU: f32 = 134.0;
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
        let status_x = left + (right - GUTTER - num_w - left).max(160.0);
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
        st.sort_desc = !matches!(col, SortCol::Name | SortCol::Status);
    }
}

fn draw_sort_arrow(painter: &Painter, x: f32, y: f32, desc: bool, color: Color32) {
    draw_icon(painter, if desc { Icon::Down } else { Icon::Up }, pos2(x, y), 10.0, color, 1.7);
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

fn heat_vals(snap: &Snapshot, cpu: f32, mem: u64, disk: u64, gpu: Option<f32>) -> (f32, f32, f32, f32) {
    let mem_base = (snap.mem_total as f64 * 0.15).max(1.0);
    let hc = if cpu.is_finite() { (cpu / 25.0).clamp(0.0, 1.0) } else { 0.0 };
    let hm = (mem as f64 / mem_base).clamp(0.0, 1.0) as f32;
    let hd = (disk as f64 / (20.0 * 1_048_576.0)).clamp(0.0, 1.0) as f32;
    let hg = gpu.map(|g| if g.is_finite() { (g / 25.0).clamp(0.0, 1.0) } else { 0.0 }).unwrap_or(0.0);
    (hc, hm, hd, hg)
}

fn draw_numbers(painter: &Painter, cells: [(Rect, String, f32); 5], p: &Palette, row_bg: Color32, heat: bool, font: FontId) {
    for (idx, (cell, text, t)) in cells.into_iter().enumerate() {
        if heat && t > 0.03 && t.is_finite() {
            let hr = Rect::from_min_max(pos2(cell.left() + 6.0, cell.top() + 5.0), pos2(cell.right() - 6.0, cell.bottom() - 5.0));
            painter.rect_filled(hr, CornerRadius::same(4), p.heat(row_bg, t));
        }
        let fg = if idx == 3 || text == "—" { p.text_secondary } else { p.text };
        let avail = (cell.width() - PAD_R - 3.0).max(0.0);
        let g = trunc_galley(painter, &text, font.clone(), fg, avail);
        let pos = pos2(cell.right() - PAD_R - g.size().x, cell.center().y - g.size().y * 0.5);
        painter.galley(pos, g, fg);
    }
}

fn draw_status(painter: &Painter, cell: Rect, p: &Palette, hung: bool, efficiency: bool) {
    let cy = cell.center().y;
    if hung {
        let col = p.warn;
        let ix = cell.left() + 8.0;
        draw_icon(painter, Icon::Warning, pos2(ix + 6.0, cy), 12.0, col, 1.5);
        let tx = ix + 16.0;
        let g = trunc_galley(painter, "Не отвечает", f_reg(11.0), col, (cell.right() - 3.0 - tx).max(0.0));
        painter.galley(pos2(tx, cy - g.size().y * 0.5), g, col);
    } else if efficiency {
        let col = p.success;
        draw_icon(painter, Icon::Leaf, pos2(cell.left() + 14.0, cy), 13.0, col, 1.5);
    }
}

fn draw_icon_for(ui: &Ui, painter: &Painter, icons: &mut IconCache, p: &Palette, center: Pos2, exe: Option<&str>, name: &str, display: &str) {
    let exe = exe.filter(|e| !e.is_empty());
    let key = match exe {
        Some(e) => e.to_string(),
        None => format!("name:{}", name),
    };
    let rect = Rect::from_center_size(center, vec2(18.0, 18.0));
    if let Some(tex) = icons.get(ui.ctx(), &key, exe) {
        painter.image(tex, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        return;
    }
    let src = if display.is_empty() { name } else { display };
    let k = if p.dark { 0.3 } else { 0.0 };
    let fills = [
        mix_color(p.cpu, Color32::BLACK, k),
        mix_color(p.mem, Color32::BLACK, k),
        mix_color(p.disk, Color32::BLACK, k),
        mix_color(p.net, Color32::BLACK, k),
        mix_color(p.gpu, Color32::BLACK, k),
    ];
    let mut h: u32 = 2166136261;
    for b in src.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    painter.rect_filled(rect, CornerRadius::same(4), fills[(h as usize) % fills.len()]);
    let ch = src.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().next().unwrap_or(c)).unwrap_or('?');
    let g = painter.layout_no_wrap(ch.to_string(), f_semi(10.0), Color32::WHITE);
    painter.galley(pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
}

fn toggle_row(row: &Row, st: &mut ProcessesState) {
    match row {
        Row::Group { kind, .. } => {
            let idx = kind.index();
            st.expanded_groups[idx] = !st.expanded_groups[idx];
        }
        Row::App { key, expanded, .. } => {
            if *expanded {
                st.expanded_apps.remove(key);
            } else {
                st.expanded_apps.insert(key.clone());
            }
        }
        _ => {}
    }
}

fn proc_cells(cols: &Cols, rect: Rect, snap: &Snapshot, pr: &ProcInfo) -> [(Rect, String, f32); 5] {
    let (hc, hm, hd, hg) = heat_vals(snap, pr.cpu, pr.memory, pr.disk_bps(), pr.gpu);
    [
        (cols.cpu(rect), fmt_pct(pr.cpu), hc),
        (cols.mem(rect), fmt_bytes(pr.memory), hm),
        (cols.disk(rect), fmt_rate_disk(pr.disk_bps()), hd),
        (cols.net(rect), "—".to_string(), 0.0),
        (cols.gpu(rect), pr.gpu.map(fmt_pct1).unwrap_or_else(|| "—".to_string()), hg),
    ]
}

fn draw_row(ui: &mut Ui, cols: &Cols, row_w: f32, p: &Palette, snap: &Snapshot, st: &mut ProcessesState, icons: &mut IconCache, row: &Row) {
    let (rect, resp) = ui.allocate_exact_size(vec2(row_w, ROW_H), Sense::click());
    let key = rows::row_key(row, snap);
    let selected = st.selected.as_ref() == Some(&key);
    let expandable = matches!(row, Row::Group { .. } | Row::App { .. });
    let chev_cx = match row {
        Row::Group { .. } => cols.left + 18.0,
        Row::App { .. } => cols.left + 22.0,
        _ => 0.0,
    };
    let chev_zone = Rect::from_center_size(pos2(chev_cx, rect.center().y), vec2(26.0, ROW_H));
    let in_chev = expandable && ui.ctx().pointer_hover_pos().is_some_and(|pp| chev_zone.contains(pp));

    let mut toggled = false;
    if resp.secondary_clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            st.selected = Some(key.clone());
            st.menu = Some(MenuState { kind: MenuKind::Context, pos, target: Some(key.clone()) });
        }
    } else if expandable {
        let on_chev = resp.interact_pointer_pos().is_some_and(|pp| chev_zone.contains(pp));
        if resp.double_clicked() {
            st.selected = Some(key.clone());
            toggled = !on_chev;
        } else if resp.clicked() {
            st.selected = Some(key.clone());
            toggled = on_chev;
        }
    } else if resp.clicked() {
        st.selected = Some(key.clone());
    }
    if toggled {
        toggle_row(row, st);
    }
    if in_chev {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let painter = ui.painter().clone();
    let base = if matches!(row, Row::Group { .. }) { p.bg_group } else { p.bg };
    let row_bg = if selected { p.bg_row_selected } else if resp.hovered() { p.bg_row_hover } else { base };
    painter.rect_filled(rect, CornerRadius::ZERO, row_bg);
    let cy = rect.center().y;

    match row {
        Row::Group { kind, count, expanded, agg } => {
            let chev = if *expanded { Icon::ChevronDown } else { Icon::ChevronRight };
            draw_icon(&painter, chev, pos2(chev_cx, cy), 14.0, p.text_secondary, 1.5);
            let title = format!("{} ({})", kind.title_ru(), count);
            let tx = cols.left + 34.0;
            let g = trunc_galley(&painter, &title, f_semi(13.5), p.text, (cols.status_x - 8.0 - tx).max(0.0));
            painter.galley(pos2(tx, cy - g.size().y * 0.5), g, p.text);
            let cells = [
                (cols.cpu(rect), fmt_pct(agg.cpu), 0.0),
                (cols.mem(rect), fmt_bytes(agg.mem), 0.0),
                (cols.disk(rect), fmt_rate_disk(agg.disk), 0.0),
                (cols.net(rect), "—".to_string(), 0.0),
                (cols.gpu(rect), agg.gpu().map(fmt_pct1).unwrap_or_else(|| "—".to_string()), 0.0),
            ];
            draw_numbers(&painter, cells, p, row_bg, false, f_reg(13.0));
        }
        Row::App { name, base, expanded, agg, exe, hung, efficient, rep, .. } => {
            let chev = if *expanded { Icon::ChevronDown } else { Icon::ChevronRight };
            draw_icon(&painter, chev, pos2(chev_cx, cy), 13.0, p.text_secondary, 1.5);
            let rp = &snap.procs[*rep];
            draw_icon_for(ui, &painter, icons, p, pos2(cols.left + 46.0, cy), exe.as_deref().or(rp.exe.as_deref()), &rp.name, base);
            let tx = cols.left + 64.0;
            let g = trunc_galley(&painter, name, f_reg(13.0), p.text, (cols.status_x - 8.0 - tx).max(0.0));
            painter.galley(pos2(tx, cy - g.size().y * 0.5), g, p.text);
            draw_status(&painter, cols.status(rect), p, *hung, *efficient);
            let (hc, hm, hd, hg) = heat_vals(snap, agg.cpu, agg.mem, agg.disk, agg.gpu());
            let cells = [
                (cols.cpu(rect), fmt_pct(agg.cpu), hc),
                (cols.mem(rect), fmt_bytes(agg.mem), hm),
                (cols.disk(rect), fmt_rate_disk(agg.disk), hd),
                (cols.net(rect), "—".to_string(), 0.0),
                (cols.gpu(rect), agg.gpu().map(fmt_pct1).unwrap_or_else(|| "—".to_string()), hg),
            ];
            draw_numbers(&painter, cells, p, row_bg, true, f_reg(13.0));
        }
        Row::Proc { proc_idx } => {
            let pr = &snap.procs[*proc_idx];
            draw_icon_for(ui, &painter, icons, p, pos2(cols.left + 46.0, cy), pr.exe.as_deref(), &pr.name, rows::proc_display(pr));
            let tx = cols.left + 64.0;
            let g = trunc_galley(&painter, rows::proc_display(pr), f_reg(13.0), p.text, (cols.status_x - 8.0 - tx).max(0.0));
            painter.galley(pos2(tx, cy - g.size().y * 0.5), g, p.text);
            draw_status(&painter, cols.status(rect), p, pr.hung, pr.efficiency);
            draw_numbers(&painter, proc_cells(cols, rect, snap, pr), p, row_bg, true, f_reg(13.0));
        }
        Row::Child { proc_idx } => {
            let pr = &snap.procs[*proc_idx];
            painter.circle_filled(pos2(cols.left + 68.0, cy), 2.0, p.text_tertiary);
            let tx = cols.left + 78.0;
            let label = if pr.name.is_empty() { rows::proc_display(pr) } else { pr.name.as_str() };
            let g = trunc_galley(&painter, label, f_reg(12.0), p.text_secondary, (cols.status_x - 8.0 - tx).max(0.0));
            painter.galley(pos2(tx, cy - g.size().y * 0.5), g, p.text_secondary);
            draw_status(&painter, cols.status(rect), p, pr.hung, pr.efficiency);
            draw_numbers(&painter, proc_cells(cols, rect, snap, pr), p, row_bg, true, f_reg(12.5));
        }
    }
}

pub fn body(ui: &mut Ui, rect: Rect, p: &Palette, snap: &Snapshot, st: &mut ProcessesState, icons: &mut IconCache, list: &[Row]) {
    let cols = Cols::new(rect.left(), rect.right());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, p.bg);
    if ui.interact(rect, ui.id().with("proc_table_bg"), Sense::click()).clicked() {
        st.selected = None;
    }
    if list.is_empty() {
        painter.text(pos2(rect.center().x, rect.top() + 88.0), egui::Align2::CENTER_CENTER, "Ничего не найдено", f_reg(15.0), p.text_tertiary);
        return;
    }
    let row_w = rect.width();
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            egui::ScrollArea::vertical()
                .id_salt("proc_table")
                .auto_shrink([false, false])
                .show_rows(ui, ROW_H, list.len(), |ui, range| {
                    for i in range {
                        draw_row(ui, &cols, row_w, p, snap, st, icons, &list[i]);
                    }
                });
        },
    );
}

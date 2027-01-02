use super::{ProcessesState, RowKey, SortCol};
use crate::model::{GroupKind, ProcInfo, Snapshot};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default)]
pub struct Agg {
    pub cpu: f32,
    pub mem: u64,
    pub disk: u64,
    pub gpu_sum: f32,
    pub gpu_any: bool,
    pub count: usize,
}

impl Agg {
    pub fn add_proc(&mut self, p: &ProcInfo) {
        self.cpu += p.cpu;
        self.mem = self.mem.saturating_add(p.memory);
        self.disk = self.disk.saturating_add(p.disk_bps());
        if let Some(g) = p.gpu {
            if g.is_finite() {
                self.gpu_sum += g.max(0.0);
                self.gpu_any = true;
            }
        }
        self.count += 1;
    }

    pub fn merge(&mut self, other: &Agg) {
        self.cpu += other.cpu;
        self.mem = self.mem.saturating_add(other.mem);
        self.disk = self.disk.saturating_add(other.disk);
        self.gpu_sum += other.gpu_sum;
        self.gpu_any |= other.gpu_any;
        self.count += other.count;
    }

    pub fn gpu(&self) -> Option<f32> {
        self.gpu_any.then_some(self.gpu_sum)
    }
}

#[derive(Clone, Debug)]
pub enum Row {
    Group { kind: GroupKind, count: usize, expanded: bool, agg: Agg },
    App {
        key: String,
        name: String,
        base: String,
        expanded: bool,
        agg: Agg,
        exe: Option<String>,
        hung: bool,
        efficient: bool,
        rep: usize,
    },
    Child { proc_idx: usize },
    Proc { proc_idx: usize },
}

pub fn proc_display(p: &ProcInfo) -> &str {
    if p.display.is_empty() {
        &p.name
    } else {
        &p.display
    }
}

pub fn app_key_of(p: &ProcInfo) -> String {
    match p.app_key.as_deref() {
        Some(k) if !k.is_empty() => k.to_string(),
        _ => p.name.to_lowercase(),
    }
}

pub fn row_key(row: &Row, snap: &Snapshot) -> RowKey {
    match row {
        Row::Group { kind, .. } => RowKey::Group(*kind),
        Row::App { key, .. } => RowKey::App(key.clone()),
        Row::Child { proc_idx } | Row::Proc { proc_idx } => RowKey::Proc(snap.procs[*proc_idx].pid),
    }
}

pub fn resolve_key<'a>(snap: &'a Snapshot, key: &RowKey) -> Vec<&'a ProcInfo> {
    match key {
        RowKey::Proc(pid) => snap.procs.iter().filter(|p| p.pid == *pid).collect(),
        RowKey::App(k) => snap.procs.iter().filter(|p| p.category == GroupKind::Apps && app_key_of(p) == *k).collect(),
        RowKey::Group(kind) => snap.procs.iter().filter(|p| p.category == *kind).collect(),
    }
}

pub fn key_exists(snap: &Snapshot, key: &RowKey) -> bool {
    match key {
        RowKey::Group(_) => true,
        RowKey::App(k) => snap.procs.iter().any(|p| p.category == GroupKind::Apps && app_key_of(p) == *k),
        RowKey::Proc(pid) => snap.procs.iter().any(|p| p.pid == *pid),
    }
}

fn flip(ord: Ordering, desc: bool) -> Ordering {
    if desc {
        ord.reverse()
    } else {
        ord
    }
}

fn cmp_f32(a: f32, b: f32) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

fn status_rank(hung: bool, eff: bool) -> u8 {
    if hung {
        0
    } else if eff {
        1
    } else {
        2
    }
}

fn matches(p: &ProcInfo, q: &str) -> bool {
    let has = |s: &str| !s.is_empty() && s.to_lowercase().contains(q);
    has(&p.name)
        || has(&p.display)
        || has(&p.publisher)
        || has(&p.user)
        || has(&p.cmd)
        || p.exe.as_deref().is_some_and(has)
        || p.pid.to_string().contains(q)
}

struct AppAcc {
    key: String,
    sort_name: String,
    name: String,
    exe: Option<String>,
    agg: Agg,
    hung: bool,
    efficient: bool,
    idxs: Vec<usize>,
}

fn cmp_apps(a: &AppAcc, b: &AppAcc, col: SortCol, desc: bool) -> Ordering {
    let ord = match col {
        SortCol::Name => a.sort_name.cmp(&b.sort_name),
        SortCol::Status => status_rank(a.hung, a.efficient).cmp(&status_rank(b.hung, b.efficient)),
        SortCol::Cpu => cmp_f32(a.agg.cpu, b.agg.cpu),
        SortCol::Memory => a.agg.mem.cmp(&b.agg.mem),
        SortCol::Disk => a.agg.disk.cmp(&b.agg.disk),
        SortCol::Network => Ordering::Equal,
        SortCol::Gpu => cmp_f32(a.agg.gpu_sum, b.agg.gpu_sum),
    };
    flip(ord, desc).then_with(|| a.sort_name.cmp(&b.sort_name)).then_with(|| a.key.cmp(&b.key))
}

fn build_apps(snap: &Snapshot, idxs: &[usize], st: &ProcessesState, emit: bool) -> (Agg, usize, Vec<Row>) {
    let mut order: Vec<AppAcc> = Vec::new();
    let mut pos: HashMap<String, usize> = HashMap::new();
    for &i in idxs {
        let p = &snap.procs[i];
        let key = app_key_of(p);
        let slot = *pos.entry(key.clone()).or_insert_with(|| {
            let s = order.len();
            order.push(AppAcc {
                key: key.clone(),
                sort_name: String::new(),
                name: String::new(),
                exe: None,
                agg: Agg::default(),
                hung: false,
                efficient: true,
                idxs: Vec::new(),
            });
            s
        });
        let acc = &mut order[slot];
        acc.agg.add_proc(p);
        if acc.name.is_empty() && !p.display.is_empty() {
            acc.name = p.display.clone();
        }
        if acc.exe.is_none() {
            if let Some(e) = p.exe.as_deref().filter(|e| !e.is_empty()) {
                acc.exe = Some(e.to_string());
            }
        }
        acc.hung |= p.hung;
        acc.efficient &= p.efficiency;
        acc.idxs.push(i);
    }
    for acc in &mut order {
        if acc.name.is_empty() {
            let n = snap.procs[acc.idxs[0]].name.clone();
            acc.name = if n.is_empty() { acc.key.clone() } else { n };
        }
        acc.sort_name = acc.name.to_lowercase();
    }
    order.sort_by(|a, b| cmp_apps(a, b, st.sort_col, st.sort_desc));
    let mut group_agg = Agg::default();
    let mut rows = Vec::new();
    for acc in &order {
        group_agg.merge(&acc.agg);
        if !emit {
            continue;
        }
        let count = acc.agg.count;
        let expanded = st.expanded_apps.contains(&acc.key);
        let name = if count > 1 { format!("{} ({})", acc.name, count) } else { acc.name.clone() };
        rows.push(Row::App {
            key: acc.key.clone(),
            name,
            base: acc.name.clone(),
            expanded,
            agg: acc.agg,
            exe: acc.exe.clone(),
            hung: acc.hung,
            efficient: acc.efficient,
            rep: acc.idxs[0],
        });
        if expanded {
            let mut kids = acc.idxs.clone();
            kids.sort_by(|&ia, &ib| {
                let a = &snap.procs[ia];
                let b = &snap.procs[ib];
                b.memory
                    .cmp(&a.memory)
                    .then_with(|| proc_display(a).to_lowercase().cmp(&proc_display(b).to_lowercase()))
                    .then_with(|| a.pid.cmp(&b.pid))
            });
            rows.extend(kids.into_iter().map(|proc_idx| Row::Child { proc_idx }));
        }
    }
    (group_agg, order.len(), rows)
}

fn sort_procs(snap: &Snapshot, idxs: Vec<usize>, col: SortCol, desc: bool) -> Vec<usize> {
    let names: Vec<String> = idxs.iter().map(|&i| proc_display(&snap.procs[i]).to_lowercase()).collect();
    let mut perm: Vec<usize> = (0..idxs.len()).collect();
    perm.sort_by(|&pa, &pb| {
        let a = &snap.procs[idxs[pa]];
        let b = &snap.procs[idxs[pb]];
        let ord = match col {
            SortCol::Name => names[pa].cmp(&names[pb]),
            SortCol::Status => status_rank(a.hung, a.efficiency).cmp(&status_rank(b.hung, b.efficiency)),
            SortCol::Cpu => cmp_f32(a.cpu, b.cpu),
            SortCol::Memory => a.memory.cmp(&b.memory),
            SortCol::Disk => a.disk_bps().cmp(&b.disk_bps()),
            SortCol::Network => Ordering::Equal,
            SortCol::Gpu => cmp_f32(a.gpu.unwrap_or(0.0), b.gpu.unwrap_or(0.0)),
        };
        flip(ord, desc).then_with(|| names[pa].cmp(&names[pb])).then_with(|| a.pid.cmp(&b.pid))
    });
    perm.into_iter().map(|p| idxs[p]).collect()
}

pub fn build_rows(snap: &Snapshot, st: &ProcessesState) -> Vec<Row> {
    let q = st.search.trim().to_lowercase();
    let mut buckets: [Vec<usize>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for (i, p) in snap.procs.iter().enumerate() {
        if q.is_empty() || matches(p, &q) {
            buckets[p.category.index()].push(i);
        }
    }
    let mut rows = Vec::with_capacity(snap.procs.len() + 8);
    if !buckets[0].is_empty() {
        let emit = st.expanded_groups[0];
        let (agg, app_count, app_rows) = build_apps(snap, &buckets[0], st, emit);
        rows.push(Row::Group { kind: GroupKind::Apps, count: app_count, expanded: emit, agg });
        rows.extend(app_rows);
    }
    for kind in [GroupKind::Background, GroupKind::Windows] {
        let idx = kind.index();
        let idxs = std::mem::take(&mut buckets[idx]);
        if idxs.is_empty() {
            continue;
        }
        let sorted = sort_procs(snap, idxs, st.sort_col, st.sort_desc);
        let mut agg = Agg::default();
        for &i in &sorted {
            agg.add_proc(&snap.procs[i]);
        }
        let expanded = st.expanded_groups[idx];
        let count = sorted.len();
        rows.push(Row::Group { kind, count, expanded, agg });
        if expanded {
            rows.extend(sorted.into_iter().map(|proc_idx| Row::Proc { proc_idx }));
        }
    }
    rows
}

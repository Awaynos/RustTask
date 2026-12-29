use crate::model::{History, Snapshot, HISTORY_LEN};

fn push<T>(row: &mut Vec<T>, v: T) {
    row.push(v);
    if row.len() > HISTORY_LEN {
        let extra = row.len() - HISTORY_LEN;
        row.drain(0..extra);
    }
}

fn resize_rows<T: Clone>(rows: &mut Vec<Vec<T>>, n: usize, fill: T) {
    let len = rows.first().map(|r| r.len()).unwrap_or(0);
    while rows.len() < n {
        rows.push(vec![fill.clone(); len]);
    }
    rows.truncate(n);
}

pub(super) fn push_sample(hist: &mut History, snap: &Snapshot) {
    let old_len = hist.cpu_total.len();

    let cores = snap.cpu_cores.len();
    while hist.cpu_cores.len() < cores {
        hist.cpu_cores.push(vec![0.0; old_len]);
    }
    hist.cpu_cores.truncate(cores);
    for (row, v) in hist.cpu_cores.iter_mut().zip(snap.cpu_cores.iter()) {
        push(row, *v);
    }
    push(&mut hist.cpu_total, snap.cpu_total);

    push(&mut hist.mem_used, snap.mem_used);
    push(&mut hist.mem_commit, snap.perf.commit_total);
    push(&mut hist.mem_avail, snap.mem_avail);

    resize_rows(&mut hist.disk_r, snap.disks.len(), 0u64);
    resize_rows(&mut hist.disk_w, snap.disks.len(), 0u64);
    for (i, d) in snap.disks.iter().enumerate() {
        push(&mut hist.disk_r[i], d.read_bps);
        push(&mut hist.disk_w[i], d.write_bps);
    }
    push(&mut hist.disk_total, snap.disk_total_bps());

    resize_rows(&mut hist.net_rx, snap.nets.len(), 0.0f64);
    resize_rows(&mut hist.net_tx, snap.nets.len(), 0.0f64);
    for (i, n) in snap.nets.iter().enumerate() {
        push(&mut hist.net_rx[i], n.rx_bps);
        push(&mut hist.net_tx[i], n.tx_bps);
    }
    push(&mut hist.net_total, snap.net_total_bps());

    resize_rows(&mut hist.gpu_usage, snap.gpus.len(), 0.0f32);
    resize_rows(&mut hist.gpu_mem, snap.gpus.len(), 0u64);
    for (i, g) in snap.gpus.iter().enumerate() {
        push(&mut hist.gpu_usage[i], g.usage.unwrap_or(0.0));
        push(&mut hist.gpu_mem[i], g.mem_used.unwrap_or(0));
    }
}

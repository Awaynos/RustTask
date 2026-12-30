use crate::model::{AppHistEntry, GroupKind, ProcInfo};
use std::collections::HashMap;

struct Agg {
    cpu_delta: u64,
    mem: u64,
    count: usize,
}

pub(super) fn update(history: &mut Vec<AppHistEntry>, procs: &[ProcInfo], prev_cpu: &mut HashMap<u32, u64>) {
    let mut apps: HashMap<String, (String, String)> = HashMap::new();
    for p in procs {
        if p.category != GroupKind::Apps {
            continue;
        }
        if let Some(key) = &p.app_key {
            apps.entry(key.clone()).or_insert_with(|| (p.display.clone(), p.name.clone()));
        }
    }

    let mut aggs: HashMap<String, Agg> = HashMap::new();
    for p in procs {
        let key = p.name.to_lowercase();
        if !apps.contains_key(&key) {
            continue;
        }
        let delta = match prev_cpu.get(&p.pid) {
            Some(&old) => old.saturating_sub(p.cpu_time_ms),
            None => 0,
        };
        let slot = aggs.entry(key).or_insert(Agg { cpu_delta: 0, mem: 0, count: 0 });
        slot.cpu_delta = slot.cpu_delta.saturating_add(delta);
        slot.mem = slot.mem.saturating_add(p.memory);
        slot.count += 1;
    }

    prev_cpu.clear();
    for p in procs {
        prev_cpu.insert(p.pid, p.cpu_time_ms);
    }

    for (key, (display, exe)) in &apps {
        let agg = aggs.get(key);
        let idx = match history.iter().position(|e| e.exe.eq_ignore_ascii_case(key)) {
            Some(i) => i,
            None => {
                history.push(AppHistEntry {
                    exe: exe.clone(),
                    name: display.clone(),
                    ..Default::default()
                });
                history.len() - 1
            }
        };
        let e = &mut history[idx];
        e.name = display.clone();
        e.exe = exe.clone();
        if let Some(a) = agg {
            e.cpu_time_ms = e.cpu_time_ms.saturating_add(a.cpu_delta);
            e.peak_memory = e.peak_memory.max(a.mem);
            e.last_memory = a.mem;
            e.processes = a.count;
        }
    }

    for e in history.iter_mut() {
        if !apps.contains_key(&e.name.to_lowercase()) {
            e.processes = 0;
            e.last_memory = 0;
        }
    }

    history.sort_by(|a, b| {
        b.cpu_time_ms
            .cmp(&a.cpu_time_ms)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

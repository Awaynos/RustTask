use crate::model::FileMeta;
use crate::win;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const CACHE_LIMIT: usize = 8192;
const SERVICES_TTL: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(super) struct Caches {
    pub meta: HashMap<String, FileMeta>,
    pub sids: HashMap<String, Option<String>>,
    pub prev_cpu: HashMap<u32, u64>,
    services: HashMap<u32, String>,
    services_at: Option<Instant>,
}

impl Caches {
    pub fn ensure_meta(&mut self, exe: &str) {
        if self.meta.contains_key(exe) {
            return;
        }
        if self.meta.len() >= CACHE_LIMIT {
            self.meta.clear();
        }
        let m = win::file_version_info(exe);
        self.meta.insert(exe.to_string(), m);
    }

    pub fn ensure_sid(&mut self, sid: &str) {
        if self.sids.contains_key(sid) {
            return;
        }
        if self.sids.len() >= CACHE_LIMIT {
            self.sids.clear();
        }
        let r = win::resolve_sid(sid);
        self.sids.insert(sid.to_string(), r);
    }

    pub fn service_map(&mut self) -> &HashMap<u32, String> {
        let stale = self.services_at.map_or(true, |t| t.elapsed() >= SERVICES_TTL);
        if stale {
            let mut map = HashMap::new();
            for s in win::enum_services() {
                if s.pid != 0 {
                    map.entry(s.pid).or_insert(s.display_name);
                }
            }
            self.services = map;
            self.services_at = Some(Instant::now());
        }
        &self.services
    }
}

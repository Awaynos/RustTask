use crate::model::FileMeta;
use crate::win;
use std::collections::HashMap;

const CACHE_LIMIT: usize = 8192;

#[derive(Default)]
pub(super) struct Caches {
    pub meta: HashMap<String, FileMeta>,
    pub sids: HashMap<String, Option<String>>,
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
}

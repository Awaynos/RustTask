use super::util::{from_wide, wide};
use std::collections::HashMap;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW, PDH_CSTATUS_NEW_DATA,
    PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_INSUFFICIENT_BUFFER, PDH_MORE_DATA,
};

const PATH_TIME: &str = r"\PhysicalDisk(*)\% Disk Time";
const PATH_RESPONSE: &str = r"\PhysicalDisk(*)\Avg. Disk sec/Transfer";

pub struct DiskPerf {
    query: PDH_HQUERY,
    c_time: PDH_HCOUNTER,
    c_response: PDH_HCOUNTER,
}

// дескриптор pdh используется только потоком-владельцем
unsafe impl Send for DiskPerf {}

impl DiskPerf {
    pub fn new() -> Option<Self> {
        unsafe {
            let mut query: PDH_HQUERY = std::ptr::null_mut();
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != ERROR_SUCCESS || query.is_null() {
                return None;
            }
            let w_time = wide(PATH_TIME);
            let w_resp = wide(PATH_RESPONSE);
            let mut c_time: PDH_HCOUNTER = std::ptr::null_mut();
            let mut c_response: PDH_HCOUNTER = std::ptr::null_mut();
            let added = PdhAddEnglishCounterW(query, w_time.as_ptr(), 0, &mut c_time) == ERROR_SUCCESS
                && PdhAddEnglishCounterW(query, w_resp.as_ptr(), 0, &mut c_response) == ERROR_SUCCESS;
            // первый сбор нужен, чтобы следующий collect вернул значения счётчиков
            if !added || PdhCollectQueryData(query) != ERROR_SUCCESS {
                PdhCloseQuery(query);
                return None;
            }
            Some(Self { query, c_time, c_response })
        }
    }

    pub fn collect(&mut self) -> HashMap<String, (f32, f32)> {
        let mut out: HashMap<String, (f32, f32)> = HashMap::new();
        unsafe {
            if PdhCollectQueryData(self.query) != ERROR_SUCCESS {
                return out;
            }
            for (name, v) in read_counter(self.c_time) {
                let pct = if v.is_finite() { (v as f32).clamp(0.0, 100.0) } else { 0.0 };
                out.entry(name).or_insert((0.0, 0.0)).0 = pct;
            }
            for (name, v) in read_counter(self.c_response) {
                let ms = if v.is_finite() { ((v * 1000.0) as f32).max(0.0) } else { 0.0 };
                out.entry(name).or_insert((0.0, 0.0)).1 = ms;
            }
        }
        out
    }
}

impl Drop for DiskPerf {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

unsafe fn read_counter(counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    if counter.is_null() {
        return out;
    }
    let mut item_count = 0u32;
    let mut buf: Vec<u64> = Vec::new();
    let mut ok = false;
    for _ in 0..4 {
        let mut size = (buf.len() * 8) as u32;
        let ptr = if buf.is_empty() {
            std::ptr::null_mut()
        } else {
            buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W
        };
        let rc = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut item_count, ptr);
        if rc == ERROR_SUCCESS {
            ok = true;
            break;
        }
        if rc != PDH_MORE_DATA && rc != PDH_INSUFFICIENT_BUFFER {
            break;
        }
        let words = ((size as usize) + 7) / 8;
        buf = vec![0u64; words.max(8) + 8];
    }
    if !ok {
        return out;
    }
    let stride = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let cap = buf.len() * 8 / stride;
    let n = (item_count as usize).min(cap);
    let items = buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W;
    for i in 0..n {
        let item = std::ptr::read_unaligned(items.add(i));
        let status = item.FmtValue.CStatus;
        if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
            continue;
        }
        let name = from_wide(item.szName);
        if name.is_empty() {
            continue;
        }
        out.push((name, item.FmtValue.Anonymous.doubleValue));
    }
    out
}

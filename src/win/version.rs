use super::util::{from_wide, wide};
use crate::model::FileMeta;
use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

pub fn file_version_info(path: &str) -> FileMeta {
    let mut meta = FileMeta::default();
    if path.is_empty() {
        return meta;
    }
    let w = wide(path);
    unsafe {
        let mut handle = 0u32;
        let size = GetFileVersionInfoSizeW(w.as_ptr(), &mut handle);
        if size == 0 {
            return meta;
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(w.as_ptr(), 0, size, data.as_mut_ptr() as *mut _) == 0 {
            return meta;
        }
        let mut trans_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut trans_len = 0u32;
        let sub = wide(r"\VarFileInfo\Translation");
        if VerQueryValueW(data.as_ptr() as *const _, sub.as_ptr(), &mut trans_ptr, &mut trans_len) == 0
            || trans_ptr.is_null()
            || trans_len < 4
        {
            return meta;
        }
        let words = std::slice::from_raw_parts(trans_ptr as *const u16, 2);
        let lang = words[0];
        let cp = words[1];
        meta.description = query_string(&data, &format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", lang, cp));
        meta.company = query_string(&data, &format!(r"\StringFileInfo\{:04x}{:04x}\CompanyName", lang, cp));
    }
    meta
}

unsafe fn query_string(data: &[u8], sub: &str) -> String {
    let w = wide(sub);
    let mut ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let mut len = 0u32;
    if VerQueryValueW(data.as_ptr() as *const _, w.as_ptr(), &mut ptr, &mut len) == 0 || ptr.is_null() || len == 0 {
        return String::new();
    }
    from_wide(ptr as *const u16).trim().to_string()
}

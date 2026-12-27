use super::util::wide;
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, WIN32_ERROR};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegEnumValueW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, REG_EXPAND_SZ, REG_SZ,
    RRF_RT_REG_BINARY, RRF_RT_REG_DWORD,
};

pub(super) fn hive_root(hive: u8) -> HKEY {
    if hive == 1 {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    }
}

pub(super) fn reg_get_string(root: HKEY, subkey: &str, value: &str, flags: u32) -> Option<String> {
    let sub = wide(subkey);
    let val = wide(value);
    let mut size: u32 = 0;
    if unsafe { RegGetValueW(root, sub.as_ptr(), val.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) } != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u16; size as usize / 2 + 1];
    let mut size2 = (buf.len() * 2) as u32;
    let rc = unsafe { RegGetValueW(root, sub.as_ptr(), val.as_ptr(), flags, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size2) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    Some(super::util::from_wide_buf(&buf))
}

pub(super) fn reg_get_dword(root: HKEY, subkey: &str, value: &str) -> Option<u32> {
    let sub = wide(subkey);
    let val = wide(value);
    let mut data: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(root, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut data as *mut u32 as *mut _, &mut size)
    };
    if rc == ERROR_SUCCESS {
        Some(data)
    } else {
        None
    }
}

pub(super) fn reg_get_binary(root: HKEY, subkey: &str, value: &str) -> Option<Vec<u8>> {
    let sub = wide(subkey);
    let val = wide(value);
    let mut size: u32 = 0;
    if unsafe { RegGetValueW(root, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_BINARY, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) } != ERROR_SUCCESS || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let mut size2 = size;
    let rc = unsafe { RegGetValueW(root, sub.as_ptr(), val.as_ptr(), RRF_RT_REG_BINARY, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size2) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    Some(buf)
}

pub(super) fn reg_enum_values(root: HKEY, subkey: &str) -> Vec<(String, String)> {
    let sub = wide(subkey);
    let mut hkey: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) };
    if rc != ERROR_SUCCESS || hkey.is_null() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut name = vec![0u16; 16384];
    let mut data = vec![0u16; 32768];
    let mut idx = 0u32;
    loop {
        let mut name_len = name.len() as u32;
        let mut ty: u32 = 0;
        let mut data_len = (data.len() * 2) as u32;
        let rc: WIN32_ERROR = unsafe {
            RegEnumValueW(hkey, idx, name.as_mut_ptr(), &mut name_len, std::ptr::null(), &mut ty, data.as_mut_ptr() as *mut u8, &mut data_len)
        };
        if rc == windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS {
            break;
        }
        if rc == ERROR_SUCCESS && (ty == REG_SZ || ty == REG_EXPAND_SZ) {
            let vname = String::from_utf16_lossy(&name[..(name_len as usize).min(name.len())]);
            let words = ((data_len as usize) / 2).min(data.len());
            let val = super::util::from_wide_buf(&data[..words]);
            if !vname.is_empty() && !val.trim().is_empty() {
                out.push((vname, val));
            }
        }
        idx += 1;
    }
    unsafe { RegCloseKey(hkey) };
    out
}

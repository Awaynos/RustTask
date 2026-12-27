use super::util::{from_wide_buf, wide};
use windows_sys::Win32::Foundation::{GetLastError, LocalFree, ERROR_INSUFFICIENT_BUFFER, HLOCAL};
use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows_sys::Win32::Security::{LookupAccountSidW, PSID, SID_NAME_USE};

pub fn resolve_sid(sid: &str) -> Option<String> {
    if sid.is_empty() {
        return None;
    }
    let wsid = wide(sid);
    unsafe {
        let mut psid: PSID = std::ptr::null_mut();
        if ConvertStringSidToSidW(wsid.as_ptr(), &mut psid) == 0 || psid.is_null() {
            return None;
        }
        let mut name = vec![0u16; 512];
        let mut domain = vec![0u16; 512];
        let mut name_len = name.len() as u32;
        let mut domain_len = domain.len() as u32;
        let mut sid_type: SID_NAME_USE = 0;
        let mut ok = LookupAccountSidW(
            std::ptr::null(),
            psid,
            name.as_mut_ptr(),
            &mut name_len,
            domain.as_mut_ptr(),
            &mut domain_len,
            &mut sid_type,
        );
        if ok == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
            if (name_len as usize) > name.len() {
                name = vec![0u16; name_len as usize + 1];
            }
            if (domain_len as usize) > domain.len() {
                domain = vec![0u16; domain_len as usize + 1];
            }
            name_len = name.len() as u32;
            domain_len = domain.len() as u32;
            ok = LookupAccountSidW(
                std::ptr::null(),
                psid,
                name.as_mut_ptr(),
                &mut name_len,
                domain.as_mut_ptr(),
                &mut domain_len,
                &mut sid_type,
            );
        }
        LocalFree(psid as HLOCAL);
        if ok == 0 {
            return None;
        }
        let n = from_wide_buf(&name);
        let d = from_wide_buf(&domain);
        if n.is_empty() {
            None
        } else if d.is_empty() {
            Some(n)
        } else {
            Some(format!("{}\\{}", d, n))
        }
    }
}

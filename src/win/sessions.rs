use super::util::from_wide_buf;
use crate::model::SessionInfo;
use windows_sys::Win32::System::RemoteDesktop::{
    WTSEnumerateSessionsW, WTSFreeMemory, WTSQuerySessionInformationW, WTSActive, WTSConnected, WTSDisconnected, WTSDomainName, WTSUserName,
    WTS_CURRENT_SERVER_HANDLE, WTS_INFO_CLASS, WTS_SESSION_INFOW,
};

pub fn enum_sessions() -> Vec<SessionInfo> {
    let mut out = Vec::new();
    unsafe {
        let mut p: *mut WTS_SESSION_INFOW = std::ptr::null_mut();
        let mut count = 0u32;
        if WTSEnumerateSessionsW(WTS_CURRENT_SERVER_HANDLE, 0, 1, &mut p, &mut count) == 0 || p.is_null() {
            return out;
        }
        for i in 0..count as usize {
            let s = &*p.add(i);
            let user = query_str(s.SessionId, WTSUserName).unwrap_or_default();
            if user.is_empty() {
                continue;
            }
            let domain = query_str(s.SessionId, WTSDomainName).unwrap_or_default();
            let state = if s.State == WTSActive {
                "Активен"
            } else if s.State == WTSConnected {
                "Подключён"
            } else if s.State == WTSDisconnected {
                "Отключён"
            } else {
                "—"
            };
            out.push(SessionInfo {
                session_id: s.SessionId,
                user,
                domain,
                state: state.to_string(),
                active: s.State == WTSActive,
            });
        }
        WTSFreeMemory(p as *mut _);
    }
    out.sort_by_key(|s| s.session_id);
    out
}

unsafe fn query_str(session: u32, class: WTS_INFO_CLASS) -> Option<String> {
    let mut buf: windows_sys::core::PWSTR = std::ptr::null_mut();
    let mut bytes = 0u32;
    if WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE, session, class, &mut buf, &mut bytes) == 0 || buf.is_null() {
        return None;
    }
    let s = if bytes >= 2 {
        from_wide_buf(std::slice::from_raw_parts(buf, bytes as usize / 2))
    } else {
        String::new()
    };
    WTSFreeMemory(buf as *mut _);
    Some(s)
}

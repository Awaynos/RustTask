use super::reg::reg_get_string;
use super::util::{from_wide, wide};
use crate::model::ServiceEntry;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ACCESS_DENIED, ERROR_MORE_DATA, ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SERVICE_NOT_ACTIVE,
};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows_sys::Win32::UI::Shell::SHLoadIndirectString;
use windows_sys::Win32::System::Services::{
    CloseServiceHandle, ControlService, EnumServicesStatusExW, OpenSCManagerW, OpenServiceW, QueryServiceStatusEx, StartServiceW,
    ENUM_SERVICE_STATUS_PROCESSW, SC_HANDLE, SC_ENUM_PROCESS_INFO, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE, SC_STATUS_PROCESS_INFO,
    SERVICE_ACCEPT_STOP, SERVICE_CONTINUE_PENDING, SERVICE_CONTROL_STOP, SERVICE_PAUSED, SERVICE_PAUSE_PENDING, SERVICE_QUERY_STATUS, SERVICE_RUNNING,
    SERVICE_START, SERVICE_START_PENDING, SERVICE_STATE_ALL, SERVICE_STATUS, SERVICE_STATUS_PROCESS, SERVICE_STOP, SERVICE_STOPPED, SERVICE_STOP_PENDING,
    SERVICE_WIN32,
};

const ACCESS_DENIED_RU: &str = "Отказано в доступе. Запустите приложение от имени администратора.";

pub fn enum_services() -> Vec<ServiceEntry> {
    let mut out = Vec::new();
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_ENUMERATE_SERVICE);
        if scm.is_null() {
            return out;
        }
        let mut buf: Vec<u8> = vec![0u8; 256 * 1024];
        let mut needed = 0u32;
        let mut returned = 0u32;
        let mut resume = 0u32;
        let mut ok = false;
        for _ in 0..8 {
            let r = EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut needed,
                &mut returned,
                &mut resume,
                std::ptr::null(),
            );
            if r != 0 {
                ok = true;
                break;
            }
            if GetLastError() == ERROR_MORE_DATA && needed as usize > buf.len() {
                buf.resize(needed as usize, 0);
                resume = 0;
                continue;
            }
            break;
        }
        CloseServiceHandle(scm);
        if !ok {
            return out;
        }
        let stride = std::mem::size_of::<ENUM_SERVICE_STATUS_PROCESSW>();
        for i in 0..returned as usize {
            let off = i * stride;
            if off + stride > buf.len() {
                break;
            }
            let e = std::ptr::read_unaligned(buf.as_ptr().add(off) as *const ENUM_SERVICE_STATUS_PROCESSW);
            let name = from_wide(e.lpServiceName);
            if name.is_empty() {
                continue;
            }
            let mut display_name = from_wide(e.lpDisplayName);
            if display_name.is_empty() {
                display_name = name.clone();
            }
            let st = e.ServiceStatusProcess;
            let state = st.dwCurrentState;
            let state_text = match state {
                SERVICE_STOPPED => "Остановлена",
                SERVICE_START_PENDING => "Запуск…",
                SERVICE_STOP_PENDING => "Остановка…",
                SERVICE_RUNNING => "Выполняется",
                SERVICE_CONTINUE_PENDING => "Продолжение…",
                SERVICE_PAUSE_PENDING => "Пауза…",
                SERVICE_PAUSED => "Приостановлена",
                _ => "—",
            };
            let sub = format!(r"SYSTEM\CurrentControlSet\Services\{}", name);
            let raw_desc = reg_get_string(HKEY_LOCAL_MACHINE, &sub, "Description", RRF_RT_REG_SZ).unwrap_or_default();
            let description = resolve_description(raw_desc);
            out.push(ServiceEntry {
                name,
                display_name,
                description,
                status: state,
                pid: if state == SERVICE_STOPPED { 0 } else { st.dwProcessId },
                state_text: state_text.to_string(),
                can_stop: (st.dwControlsAccepted & SERVICE_ACCEPT_STOP) != 0,
                can_start: state == SERVICE_STOPPED,
            });
        }
    }
    out.sort_by(|a, b| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

fn resolve_description(raw: String) -> String {
    let raw = raw.trim().to_string();
    if !raw.starts_with('@') {
        return raw;
    }
    let src = wide(&raw);
    let mut out = vec![0u16; 1024];
    let hr = unsafe { SHLoadIndirectString(src.as_ptr(), out.as_mut_ptr(), out.len() as u32, std::ptr::null()) };
    if hr >= 0 {
        let s = from_wide(out.as_ptr()).trim().to_string();
        if !s.is_empty() {
            return s;
        }
    }
    raw
}


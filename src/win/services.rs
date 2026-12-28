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

fn svc_err(action: &str, name: &str, code: u32) -> String {
    match code {
        ERROR_ACCESS_DENIED => ACCESS_DENIED_RU.into(),
        ERROR_SERVICE_DOES_NOT_EXIST => "Служба не найдена.".into(),
        n => format!("Не удалось {} службу «{}» (код {}).", action, name, n),
    }
}

unsafe fn open_service(name: &str, access: u32, action: &str) -> Result<SC_HANDLE, String> {
    let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
    if scm.is_null() {
        return Err(svc_err(action, name, GetLastError()));
    }
    let wname = wide(name);
    let svc = OpenServiceW(scm, wname.as_ptr(), access);
    let err = if svc.is_null() { GetLastError() } else { 0 };
    CloseServiceHandle(scm);
    if svc.is_null() {
        Err(svc_err(action, name, err))
    } else {
        Ok(svc)
    }
}

unsafe fn query_state(svc: SC_HANDLE, action: &str, name: &str) -> Result<u32, String> {
    let mut ssp: SERVICE_STATUS_PROCESS = std::mem::zeroed();
    let mut needed = 0u32;
    let ok = QueryServiceStatusEx(
        svc,
        SC_STATUS_PROCESS_INFO,
        &mut ssp as *mut SERVICE_STATUS_PROCESS as *mut u8,
        std::mem::size_of::<SERVICE_STATUS_PROCESS>() as u32,
        &mut needed,
    );
    if ok == 0 {
        return Err(svc_err(action, name, GetLastError()));
    }
    Ok(ssp.dwCurrentState)
}

unsafe fn wait_state(svc: SC_HANDLE, target: u32, action: &str, name: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if query_state(svc, action, name)? == target {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("Не удалось {} службу «{}» (превышено время ожидания).", action, name));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

pub fn service_start(name: &str) -> Result<(), String> {
    unsafe {
        let svc = open_service(name, SERVICE_START | SERVICE_QUERY_STATUS, "запустить")?;
        let res = (|| -> Result<(), String> {
            if StartServiceW(svc, 0, std::ptr::null()) == 0 {
                let err = GetLastError();
                if err != ERROR_SERVICE_ALREADY_RUNNING {
                    return Err(svc_err("запустить", name, err));
                }
                return Ok(());
            }
            wait_state(svc, SERVICE_RUNNING, "запустить", name)
        })();
        CloseServiceHandle(svc);
        res
    }
}

pub fn service_stop(name: &str) -> Result<(), String> {
    unsafe {
        let svc = open_service(name, SERVICE_STOP | SERVICE_QUERY_STATUS, "остановить")?;
        let res = (|| -> Result<(), String> {
            if query_state(svc, "остановить", name)? == SERVICE_STOPPED {
                return Ok(());
            }
            let mut status: SERVICE_STATUS = std::mem::zeroed();
            if ControlService(svc, SERVICE_CONTROL_STOP, &mut status) == 0 {
                let err = GetLastError();
                if err != ERROR_SERVICE_NOT_ACTIVE {
                    return Err(svc_err("остановить", name, err));
                }
                return Ok(());
            }
            wait_state(svc, SERVICE_STOPPED, "остановить", name)
        })();
        CloseServiceHandle(svc);
        res
    }
}

pub fn service_restart(name: &str) -> Result<(), String> {
    unsafe {
        let svc = open_service(name, SERVICE_QUERY_STATUS, "перезапустить")?;
        let state = query_state(svc, "перезапустить", name);
        CloseServiceHandle(svc);
        if state? != SERVICE_STOPPED {
            service_stop(name)?;
        }
    }
    service_start(name)
}

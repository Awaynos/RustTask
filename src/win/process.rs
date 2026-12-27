use super::util::wide;
use std::path::Path;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER};
use windows_sys::Win32::System::Threading::{
    OpenProcess, SetPriorityClass, TerminateProcess, IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, PROCESS_SET_INFORMATION, PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const ACCESS_DENIED_RU: &str = "Отказано в доступе. Запустите приложение от имени администратора.";

pub fn terminate_process(pid: u32) -> Result<(), String> {
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            return Err(terminate_err(GetLastError()));
        }
        let ok = TerminateProcess(h, 1);
        let err = if ok == 0 { GetLastError() } else { 0 };
        CloseHandle(h);
        if ok != 0 {
            Ok(())
        } else {
            Err(terminate_err(err))
        }
    }
}

fn access_denied_err() -> String {
    if super::is_admin() {
        "Отказано в доступе. Процесс защищён системой.".into()
    } else {
        ACCESS_DENIED_RU.into()
    }
}

fn terminate_err(code: u32) -> String {
    match code {
        ERROR_ACCESS_DENIED => access_denied_err(),
        ERROR_INVALID_PARAMETER => "Процесс уже завершён.".into(),
        n => format!("Не удалось завершить процесс (код {}).", n),
    }
}


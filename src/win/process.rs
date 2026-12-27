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

pub fn set_efficiency(pid: u32, enable: bool) -> Result<(), String> {
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return Err(efficiency_err(GetLastError(), enable));
        }
        let class = if enable { IDLE_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS };
        let ok = SetPriorityClass(h, class);
        let err = if ok == 0 { GetLastError() } else { 0 };
        CloseHandle(h);
        if ok != 0 {
            Ok(())
        } else {
            Err(efficiency_err(err, enable))
        }
    }
}

fn efficiency_err(code: u32, enable: bool) -> String {
    match code {
        ERROR_ACCESS_DENIED => access_denied_err(),
        ERROR_INVALID_PARAMETER => "Процесс уже завершён.".into(),
        n if enable => format!("Не удалось включить режим эффективности (код {}).", n),
        n => format!("Не удалось выключить режим эффективности (код {}).", n),
    }
}

pub fn shell_execute(file: &str, params: &str) -> Result<(), String> {
    if file.trim().is_empty() {
        return Err("Не указана программа для запуска.".into());
    }
    let op = wide("open");
    let file_w = wide(file);
    let params_w = if params.trim().is_empty() { None } else { Some(wide(params)) };
    let params_ptr = params_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file_w.as_ptr(),
            params_ptr,
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if r as isize > 32 {
        Ok(())
    } else {
        Err(format!("Не удалось запустить «{}» (код {}).", file, r as isize))
    }
}

pub fn open_file_location(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if p.is_file() {
        let params = wide(&format!("/select,\"{}\"", path));
        let exe = wide("explorer.exe");
        let r = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                exe.as_ptr(),
                params.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        return if r as isize > 32 {
            Ok(())
        } else {
            Err(format!("Не удалось открыть расположение файла (код {}).", r as isize))
        };
    }
    let dir = if p.is_dir() {
        Some(p)
    } else {
        p.parent().filter(|d| !d.as_os_str().is_empty() && d.is_dir())
    };
    let Some(dir) = dir else {
        return Err(format!("Расположение «{}» не найдено.", path));
    };
    let dir_s = dir.to_string_lossy().into_owned();
    let op = wide("open");
    let target = wide(&dir_s);
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if r as isize > 32 {
        Ok(())
    } else {
        Err(format!("Не удалось открыть папку «{}» (код {}).", dir_s, r as isize))
    }
}

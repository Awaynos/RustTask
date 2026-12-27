use super::reg::reg_get_dword;
use super::util::{from_wide_buf, wide};
use crate::model::PerfInfo;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows_sys::Win32::System::ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

pub fn system_uses_light_theme() -> Option<bool> {
    let v = reg_get_dword(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    )?;
    Some(v != 0)
}

pub fn is_admin() -> bool {
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return false;
        }
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elev as *mut TOKEN_ELEVATION as *mut _,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        CloseHandle(token);
        ok != 0 && elev.TokenIsElevated != 0
    }
}

pub fn cpu_base_mhz() -> u64 {
    reg_get_dword(
        HKEY_LOCAL_MACHINE,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "~MHz",
    )
    .unwrap_or(0) as u64
}

pub fn memory_cache_bytes() -> u64 {
    perf_info().cache
}

pub fn perf_info() -> PerfInfo {
    unsafe {
        let mut pi: PERFORMANCE_INFORMATION = std::mem::zeroed();
        pi.cb = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
        if GetPerformanceInfo(&mut pi, pi.cb) == 0 {
            return PerfInfo::default();
        }
        let page = pi.PageSize as u64;
        PerfInfo {
            commit_total: (pi.CommitTotal as u64).saturating_mul(page),
            commit_limit: (pi.CommitLimit as u64).saturating_mul(page),
            cache: (pi.SystemCache as u64).saturating_mul(page),
            paged_pool: (pi.KernelPaged as u64).saturating_mul(page),
            nonpaged_pool: (pi.KernelNonpaged as u64).saturating_mul(page),
            handles: pi.HandleCount,
            processes: pi.ProcessCount,
            threads: pi.ThreadCount,
        }
    }
}

pub fn expand_env(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    let w = wide(s);
    unsafe {
        let n = ExpandEnvironmentStringsW(w.as_ptr(), std::ptr::null_mut(), 0);
        if n == 0 {
            return s.to_string();
        }
        let mut buf = vec![0u16; n as usize];
        let n2 = ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), n);
        if n2 == 0 || n2 > n {
            return s.to_string();
        }
        from_wide_buf(&buf)
    }
}

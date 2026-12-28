use super::util::from_wide_buf;
use crate::model::WindowInfo;
use std::collections::HashMap;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_CLOAKED, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows_sys::Win32::Graphics::Gdi::{RedrawWindow, RDW_FRAME, RDW_INVALIDATE, RDW_UPDATENOW};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Shell::ExtractIconExW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, EnumWindows, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsHungAppWindow, IsIconic, IsWindowVisible, IsZoomed, PostMessageW, SendMessageW, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, GWLP_WNDPROC, GWL_EXSTYLE, GW_OWNER, HICON, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP,
    HTTOPLEFT, HTTOPRIGHT, HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, WM_CLOSE, WM_NCHITTEST, WM_NCLBUTTONDOWN, WM_SETICON, WNDPROC, WS_EX_TOOLWINDOW,
};
use std::os::windows::ffi::OsStrExt;

#[link(name = "user32")]
extern "system" {
    fn ReleaseCapture() -> i32;
}

pub fn find_main_hwnd() -> isize {
    struct Ctx {
        pid: u32,
        hwnd: isize,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut Ctx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != ctx.pid || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        if !GetWindow(hwnd, GW_OWNER).is_null() || GetWindowTextLengthW(hwnd) <= 0 {
            return 1;
        }
        ctx.hwnd = hwnd as isize;
        0
    }
    let mut ctx = Ctx { pid: unsafe { GetCurrentProcessId() }, hwnd: 0 };
    unsafe {
        EnumWindows(Some(cb), &mut ctx as *mut Ctx as LPARAM);
    }
    ctx.hwnd
}

pub fn set_dark_titlebar(hwnd: isize, dark: bool) {
    if hwnd == 0 {
        return;
    }
    let flag: BOOL = if dark { 1 } else { 0 };
    unsafe {
        DwmSetWindowAttribute(
            hwnd as HWND,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &flag as *const BOOL as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
        SetWindowPos(
            hwnd as HWND,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        RedrawWindow(hwnd as HWND, std::ptr::null(), std::ptr::null_mut(), RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW);
    }
}

pub fn set_window_icons(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut big: HICON = std::ptr::null_mut();
    let mut small: HICON = std::ptr::null_mut();
    unsafe {
        if ExtractIconExW(path.as_ptr(), 0, &mut big, &mut small, 1) == 0 {
            return;
        }
        if !big.is_null() {
            SendMessageW(hwnd as HWND, WM_SETICON, ICON_BIG as usize, big as isize);
        }
        if !small.is_null() {
            SendMessageW(hwnd as HWND, WM_SETICON, ICON_SMALL as usize, small as isize);
        }
    }
}

pub fn is_maximized(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsZoomed(hwnd as HWND) } != 0
}

pub fn toggle_maximize(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        if IsZoomed(hwnd as HWND) != 0 {
            ShowWindow(hwnd as HWND, SW_RESTORE);
        } else {
            ShowWindow(hwnd as HWND, SW_MAXIMIZE);
        }
    }
}

pub fn minimize_window(hwnd: isize) {
    if hwnd != 0 {
        unsafe {
            ShowWindow(hwnd as HWND, SW_MINIMIZE);
        }
    }
}

pub fn close_window(hwnd: isize) {
    if hwnd != 0 {
        unsafe {
            PostMessageW(hwnd as HWND, WM_CLOSE, 0, 0);
        }
    }
}

pub fn is_window_active(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { GetForegroundWindow() == hwnd as HWND }
}

pub fn set_rounded_corners(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let pref: u32 = 2;
    unsafe {
        DwmSetWindowAttribute(hwnd as HWND, 33, &pref as *const u32 as *const _, std::mem::size_of::<u32>() as u32);
    }
}

static OLD_PROC: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn border_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> isize {
    let old = OLD_PROC.load(Ordering::Relaxed);
    if old == 0 {
        return 0;
    }
    let prev: WNDPROC = std::mem::transmute(old);
    let res = CallWindowProcW(prev, hwnd, msg, wparam, lparam);
    if msg != WM_NCHITTEST || res != HTCLIENT as isize || IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 {
        return res;
    }
    let mut wr: RECT = std::mem::zeroed();
    if GetWindowRect(hwnd, &mut wr) == 0 {
        return res;
    }
    let x = (lparam & 0xFFFF) as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
    let b = 6i32;
    let left = x - wr.left < b;
    let right = wr.right - x < b;
    let top = y - wr.top < b;
    let bottom = wr.bottom - y < b;
    if top && left {
        return HTTOPLEFT as isize;
    }
    if top && right {
        return HTTOPRIGHT as isize;
    }
    if bottom && left {
        return HTBOTTOMLEFT as isize;
    }
    if bottom && right {
        return HTBOTTOMRIGHT as isize;
    }
    if left {
        return HTLEFT as isize;
    }
    if right {
        return HTRIGHT as isize;
    }
    if top {
        return HTTOP as isize;
    }
    if bottom {
        return HTBOTTOM as isize;
    }
    res
}

pub fn install_border_resize(hwnd: isize) {
    if hwnd == 0 || OLD_PROC.load(Ordering::Relaxed) != 0 {
        return;
    }
    unsafe {
        let old = GetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC);
        if old == 0 {
            return;
        }
        OLD_PROC.store(old, Ordering::Relaxed);
        SetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC, border_proc as *const () as usize as isize);
    }
}

pub fn begin_window_drag(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        ReleaseCapture();
        SendMessageW(hwnd as HWND, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
    }
}

pub fn set_always_on_top(hwnd: isize, on_top: bool) {
    if hwnd == 0 {
        return;
    }
    let after = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe {
        SetWindowPos(hwnd as HWND, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn enum_visible_windows() -> HashMap<u32, WindowInfo> {
    struct Ctx {
        map: HashMap<u32, WindowInfo>,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut Ctx);
        if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
            return 1;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as usize;
        if ex & WS_EX_TOOLWINDOW as usize != 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut cloaked = 0u32;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut cloaked as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        if hr >= 0 && cloaked != 0 {
            return 1;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return 1;
        }
        let title = from_wide_buf(&buf[..n as usize]);
        let title = title.trim().to_string();
        if title.is_empty() {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }
        let hung = IsHungAppWindow(hwnd) != 0;
        ctx.map.entry(pid).or_insert(WindowInfo { title, hung });
        1
    }
    let mut ctx = Ctx { map: HashMap::new() };
    unsafe {
        EnumWindows(Some(cb), &mut ctx as *mut Ctx as LPARAM);
    }
    ctx.map
}

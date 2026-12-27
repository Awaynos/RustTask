use super::util::wide;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    HBITMAP, HDC, HGDIOBJ,
};
use windows_sys::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

const MAX_ICON_SIDE: i32 = 1024;

pub fn extract_icon(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    if path.is_empty() {
        return None;
    }
    let wpath = wide(path);
    let mut sfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let r = unsafe {
        SHGetFileInfoW(
            wpath.as_ptr(),
            0,
            &mut sfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if r == 0 || sfi.hIcon.is_null() {
        return None;
    }
    let icon = sfi.hIcon;
    let out = unsafe { icon_to_rgba(icon) };
    unsafe { DestroyIcon(icon) };
    out
}

unsafe fn icon_to_rgba(icon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut ii: ICONINFO = std::mem::zeroed();
    if GetIconInfo(icon, &mut ii) == 0 {
        return None;
    }
    let out = if ii.hbmColor.is_null() || ii.hbmMask.is_null() {
        None
    } else {
        read_bitmaps(ii.hbmColor, ii.hbmMask)
    };
    if !ii.hbmColor.is_null() {
        DeleteObject(ii.hbmColor as HGDIOBJ);
    }
    if !ii.hbmMask.is_null() {
        DeleteObject(ii.hbmMask as HGDIOBJ);
    }
    out
}

unsafe fn read_bitmaps(color: HBITMAP, mask: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut bm: BITMAP = std::mem::zeroed();
    if GetObjectW(color as HGDIOBJ, std::mem::size_of::<BITMAP>() as i32, &mut bm as *mut BITMAP as *mut _) == 0 {
        return None;
    }
    let w = bm.bmWidth;
    let h = bm.bmHeight;
    if w <= 0 || h <= 0 || w > MAX_ICON_SIDE || h > MAX_ICON_SIDE {
        return None;
    }
    let screen = GetDC(std::ptr::null_mut());
    if screen.is_null() {
        return None;
    }
    let dc = CreateCompatibleDC(screen);
    let out = if dc.is_null() {
        None
    } else {
        let r = read_pixels(dc, color, mask, w, h);
        DeleteDC(dc);
        r
    };
    ReleaseDC(std::ptr::null_mut(), screen);
    out
}

unsafe fn read_pixels(dc: HDC, color: HBITMAP, mask: HBITMAP, w: i32, h: i32) -> Option<(u32, u32, Vec<u8>)> {
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    let px = w as usize * h as usize;
    let mut bgra = vec![0u8; px * 4];
    if GetDIBits(dc, color, 0, h as u32, bgra.as_mut_ptr() as *mut _, &mut bi, DIB_RGB_COLORS) == 0 {
        return None;
    }
    let mut rgba = vec![0u8; px * 4];
    let mut has_alpha = false;
    for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = src[3];
        if src[3] != 0 {
            has_alpha = true;
        }
    }
    if !has_alpha {
        let mut mbi: BITMAPINFO = std::mem::zeroed();
        mbi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        mbi.bmiHeader.biWidth = w;
        mbi.bmiHeader.biHeight = -h;
        mbi.bmiHeader.biPlanes = 1;
        mbi.bmiHeader.biBitCount = 1;
        mbi.bmiHeader.biCompression = BI_RGB;
        let stride = ((w as usize) + 31) / 32 * 4;
        let mut bits = vec![0u8; stride * h as usize];
        if GetDIBits(dc, mask, 0, h as u32, bits.as_mut_ptr() as *mut _, &mut mbi, DIB_RGB_COLORS) == 0 {
            return None;
        }
        for y in 0..h as usize {
            for x in 0..w as usize {
                let bit = bits[y * stride + x / 8] >> (7 - (x % 8)) & 1;
                rgba[(y * w as usize + x) * 4 + 3] = if bit != 0 { 0 } else { 255 };
            }
        }
    }
    Some((w as u32, h as u32, rgba))
}

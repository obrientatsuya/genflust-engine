//! Brand icon (owner-provided `icone_ascii.ico`, 2026-12-29): the pure part is
//! compiled without `gpui` and validates/materialises the ICO; the GPUI layer
//! applies it to the native window (Windows: `WM_SETICON`; other platforms are
//! a no-op because GPUI 0.2.2 has no cross-platform window icon API).

/// Owner-provided ASCII-art mark (techno-medieval, black and white).
pub const BRAND_ICON_SHA256: &str =
    "2f1dc3c5cdf4a1a092dca8b47955415a93599b8f70bef9a6d6337590309d35a1";
pub const BRAND_ICON_LEN: usize = 45_512;
pub const BRAND_ICON_BYTES: &[u8] = include_bytes!("../assets/brand/icone_ascii.ico");

/// True when `bytes` start with a well-formed ICO directory header
/// (`reserved=0`, `type=1`, at least one image) and every directory entry
/// points inside the file.
pub fn is_valid_ico(bytes: &[u8]) -> bool {
    if bytes.len() < 6 || bytes[0] != 0 || bytes[1] != 0 || bytes[2] != 1 || bytes[3] != 0 {
        return false;
    }
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    if count == 0 || bytes.len() < 6 + count * 16 {
        return false;
    }
    for i in 0..count {
        let e = 6 + i * 16;
        let size = u32::from_le_bytes([bytes[e + 8], bytes[e + 9], bytes[e + 10], bytes[e + 11]]);
        let off = u32::from_le_bytes([bytes[e + 12], bytes[e + 13], bytes[e + 14], bytes[e + 15]]);
        if off as usize + size as usize > bytes.len() {
            return false;
        }
    }
    true
}

/// Writes the embedded ICO to a deterministic temp path (idempotent) and
/// returns it. Win32 `LoadImageW` needs a file path; the file is tiny and
/// reused across launches.
pub fn icon_file_path() -> Result<std::path::PathBuf, std::io::Error> {
    let path =
        std::env::temp_dir().join(format!("genflust-brand-{}.ico", &BRAND_ICON_SHA256[..12]));
    let up_to_date = match std::fs::metadata(&path) {
        Ok(meta) if meta.len() as usize == BRAND_ICON_BYTES.len() => std::fs::read(&path)
            .map(|b| b == BRAND_ICON_BYTES)
            .unwrap_or(false),
        _ => false,
    };
    if !up_to_date {
        std::fs::write(&path, BRAND_ICON_BYTES)?;
    }
    Ok(path)
}

#[cfg(all(target_os = "windows", feature = "gpui"))]
mod win {
    use std::ffi::c_void;

    pub type Hwnd = *mut c_void;
    pub type Hicon = *mut c_void;

    pub const WM_SETICON: u32 = 0x0080;
    pub const ICON_SMALL: usize = 0;
    pub const ICON_BIG: usize = 1;
    pub const IMAGE_ICON: u32 = 1;
    pub const LR_LOADFROMFILE: u32 = 0x0010;
    pub const SM_CXICON: i32 = 11;
    pub const SM_CYICON: i32 = 12;
    pub const SM_CXSMICON: i32 = 49;
    pub const SM_CYSMICON: i32 = 50;

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn LoadImageW(
            hinst: *mut c_void,
            name: *const u16,
            r#type: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> Hicon;
        pub fn SendMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        pub fn GetSystemMetrics(index: i32) -> i32;
    }
}

/// Applies the brand icon to a GPUI window. Windows: `LoadImageW` from the
/// materialised ICO + `WM_SETICON` (big and small). Other SOs: no-op (`Ok`),
/// because GPUI 0.2.2 exposes no window icon API there.
#[cfg(feature = "gpui")]
pub fn apply_window_icon(window: &gpui::Window) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        // gpui::Window has an inherent `window_handle()` returning its own AnyWindowHandle;
        // use the raw-window-handle trait explicitly to get the Win32 HWND.
        let handle = HasWindowHandle::window_handle(window)
            .map_err(|e| format!("window handle unavailable: {e}"))?;
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return Ok(());
        };
        let hwnd = win32.hwnd.get() as win::Hwnd;
        let ico = icon_file_path().map_err(|e| format!("brand icon temp file: {e}"))?;
        let mut wide: Vec<u16> =
            std::os::windows::ffi::OsStrExt::encode_wide(ico.as_os_str()).collect();
        wide.push(0);
        unsafe {
            let (big_w, big_h) = (
                win::GetSystemMetrics(win::SM_CXICON),
                win::GetSystemMetrics(win::SM_CYICON),
            );
            let (small_w, small_h) = (
                win::GetSystemMetrics(win::SM_CXSMICON),
                win::GetSystemMetrics(win::SM_CYSMICON),
            );
            let big = win::LoadImageW(
                std::ptr::null_mut(),
                wide.as_ptr(),
                win::IMAGE_ICON,
                big_w,
                big_h,
                win::LR_LOADFROMFILE,
            );
            let small = win::LoadImageW(
                std::ptr::null_mut(),
                wide.as_ptr(),
                win::IMAGE_ICON,
                small_w,
                small_h,
                win::LR_LOADFROMFILE,
            );
            if big.is_null() || small.is_null() {
                return Err("LoadImageW returned null for the brand ICO".into());
            }
            win::SendMessageW(hwnd, win::WM_SETICON, win::ICON_BIG, big as isize);
            win::SendMessageW(hwnd, win::WM_SETICON, win::ICON_SMALL, small as isize);
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        Ok(())
    }
}

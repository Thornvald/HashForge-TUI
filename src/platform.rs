#[cfg(windows)]
pub fn apply_windows_branding() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Console::GetConsoleWindow;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTSIZE,
        LR_SHARED, WM_SETICON,
    };

    fn wstr(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    unsafe {
        let app_id = wstr("HashForge.TUI");
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());

        let hwnd = GetConsoleWindow();
        if hwnd.is_null() {
            return;
        }

        let hinstance = GetModuleHandleW(std::ptr::null());
        if hinstance.is_null() {
            return;
        }

        // winres embeds the primary icon at resource id 1.
        let icon_id_ptr = 1usize as *const u16;
        let hicon = LoadImageW(
            hinstance,
            icon_id_ptr,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        ) as HICON;

        if !hicon.is_null() {
            let _ = SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hicon as isize);
            let _ = SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, hicon as isize);
        }
    }
}

#[cfg(not(windows))]
pub fn apply_windows_branding() {}

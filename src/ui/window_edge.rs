//! Turns off the thin grey edge that Windows 11 draws around windows.

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DwmSetWindowAttribute,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::EnumThreadWindows;

/// Applies to every window of the calling thread; Windows 10 ignores it.
pub fn remove() {
    // SAFETY: the callback only uses the window it is given.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(remove_from), 0) };
}

unsafe extern "system" fn remove_from(window: HWND, _: LPARAM) -> i32 {
    let color = DWMWA_COLOR_NONE;
    // SAFETY: `color` outlives the call and its size is given.
    unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_BORDER_COLOR as u32,
            (&raw const color).cast(),
            size_of_val(&color) as u32,
        )
    };
    1
}

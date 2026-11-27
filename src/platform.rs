//! Ce que GPUI ne fait pas sous Windows : masquer le curseur au-dessus du canevas (le pinceau et
//! la gomme dessinent leur propre cercle, comme `cursor: none` dans la version web), et retirer le
//! liseré clair que Windows 11 trace autour des fenêtres.

#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use gpui_kit::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DwmSetWindowAttribute,
    };
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, HTCLIENT, SendMessageW, SetCursor, WM_MOUSEMOVE, WM_SETCURSOR,
        WindowFromPoint,
    };

    static HIDDEN: AtomicBool = AtomicBool::new(false);
    static HWND_: AtomicIsize = AtomicIsize::new(0);

    fn hwnd(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
            _ => None,
        }
    }

    pub fn install(window: &Window) {
        let Some(hwnd) = hwnd(window) else { return };
        HWND_.store(hwnd as isize, Ordering::Relaxed);
        unsafe {
            let none = DWMWA_COLOR_NONE;
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR as u32,
                (&none as *const u32).cast(),
                size_of::<u32>() as u32,
            );
            SetWindowSubclass(hwnd, Some(frame_proc), 1, 0);
        }
    }

    unsafe extern "system" fn frame_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if msg == WM_SETCURSOR
            && (lparam & 0xffff) as u32 == HTCLIENT
            && HIDDEN.load(Ordering::Relaxed)
        {
            unsafe { SetCursor(std::ptr::null_mut()) };
            return 1;
        }
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    /// Masque ou rend le curseur au-dessus de la fenêtre.
    pub fn hide_cursor(hidden: bool) {
        if HIDDEN.swap(hidden, Ordering::Relaxed) == hidden {
            return;
        }
        let hwnd = HWND_.load(Ordering::Relaxed) as HWND;
        if hwnd.is_null() {
            return;
        }
        unsafe {
            // seulement si la souris est sur la fenêtre : Windows redemande alors le curseur
            let mut p = std::mem::zeroed();
            if GetCursorPos(&mut p) != 0 && WindowFromPoint(p) == hwnd {
                let l = (HTCLIENT | (WM_MOUSEMOVE << 16)) as LPARAM;
                SendMessageW(hwnd, WM_SETCURSOR, hwnd as WPARAM, l);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn install(_: &gpui_kit::Window) {}
    pub fn hide_cursor(_: bool) {}
}

pub use imp::{hide_cursor, install};

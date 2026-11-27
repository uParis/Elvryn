//! Le cadre de la fenêtre sous Windows, quand l'application dessine sa propre barre de titre.
//!
//! Sans décorations, Windows 11 garde deux traces de son cadre : une bordure d'un pixel tout
//! autour, et une rangée d'un pixel en haut que winit lui réserve pour que la fenêtre garde son
//! ombre ; Windows la peint en noir. On retire la bordure, on rend toute la fenêtre à
//! l'application, et l'ombre vient du cadre de Windows étendu d'un pixel sous notre contenu,
//! qui le recouvre. Restent l'ombre et les coins arrondis, rien d'autre.

#[cfg(windows)]
pub fn install(window: &impl raw_window_handle::HasWindowHandle) {
    use raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;
    use windows_sys::Win32::UI::Shell::SetWindowSubclass;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    };

    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return;
    };
    let hwnd = win.hwnd.get() as _;
    unsafe {
        // sans effet avant Windows 11, qui n'a pas cette bordure
        let none = DWMWA_COLOR_NONE;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            (&raw const none).cast(),
            size_of::<u32>() as u32,
        );
        SetWindowSubclass(hwnd, Some(frame_proc), 1, 0);
        let shadow = MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 1,
            cyBottomHeight: 0,
        };
        DwmExtendFrameIntoClientArea(hwnd, &shadow);
        // Windows recalcule le cadre avec la nouvelle règle
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// Passe avant winit : hors agrandissement, toute la fenêtre est zone cliente. Agrandie, la
/// fenêtre reste confiée à winit, qui la limite à la zone de travail de l'écran.
#[cfg(windows)]
unsafe extern "system" fn frame_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::Shell::DefSubclassProc;
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsZoomed, WM_NCCALCSIZE};

    unsafe {
        if msg == WM_NCCALCSIZE && wparam != 0 && IsZoomed(hwnd) == 0 {
            return 0;
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

#[cfg(not(windows))]
pub fn install(_window: &impl raw_window_handle::HasWindowHandle) {}

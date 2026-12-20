#[cfg(windows)]
mod imp {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt, sync::atomic::{AtomicIsize, Ordering}, thread, time::Duration};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    static HWND_VALUE: AtomicIsize = AtomicIsize::new(0);
    static ORIGINAL_WNDPROC: AtomicIsize = AtomicIsize::new(0);
    const TITLE: &str = "ICC — Control Center";
    const CUSTOM_TITLEBAR_HEIGHT: i32 = 42;
    const BUTTONS_REGION_WIDTH: i32 = 116;

    fn wide(s: &str) -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() }
    fn hwnd() -> HWND { HWND_VALUE.load(Ordering::SeqCst) as HWND }

    unsafe extern "system" fn icc_window_proc(
        window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM
    ) -> LRESULT {
        if message == WM_NCHITTEST {
            let packed = lparam as u32;
            let mut point = POINT {
                x: (packed as u16 as i16) as i32,
                y: ((packed >> 16) as u16 as i16) as i32,
            };
            let mut rect: RECT = std::mem::zeroed();
            if GetClientRect(window, &mut rect) != 0 && ScreenToClient(window, &mut point) != 0 {
                // Let Windows own dragging for the empty title-bar area. Keep the
                // three custom caption buttons in the normal client hit-test area.
                if point.y >= 0
                    && point.y < CUSTOM_TITLEBAR_HEIGHT
                    && point.x >= 0
                    && point.x < (rect.right - BUTTONS_REGION_WIDTH).max(0)
                {
                    return HTCAPTION as LRESULT;
                }
            }
        }

        let previous = ORIGINAL_WNDPROC.load(Ordering::SeqCst);
        if previous != 0 {
            let proc: WNDPROC = Some(std::mem::transmute(previous));
            CallWindowProcW(proc, window, message, wparam, lparam)
        } else {
            DefWindowProcW(window, message, wparam, lparam)
        }
    }

    pub fn install() {
        let title = wide(TITLE);
        let _ = thread::Builder::new().name("icc-native-titlebar".into()).spawn(move || {
            for _ in 0..100 {
                let h = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
                if !h.is_null() {
                    unsafe {
                        let style = GetWindowLongPtrW(h, GWL_STYLE);
                        let style = (style & !(WS_CAPTION as isize))
                            | WS_THICKFRAME as isize | WS_SYSMENU as isize
                            | WS_MINIMIZEBOX as isize | WS_MAXIMIZEBOX as isize;
                        SetWindowLongPtrW(h, GWL_STYLE, style);
                        SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);

                        HWND_VALUE.store(h as isize, Ordering::SeqCst);
                        let previous = SetWindowLongPtrW(h, GWLP_WNDPROC, icc_window_proc as usize as isize);
                        if previous != 0 {
                            ORIGINAL_WNDPROC.store(previous, Ordering::SeqCst);
                        }
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
    }

    // Kept as a harmless compatibility shim; dragging is handled by WM_NCHITTEST.
    pub fn drag() {}
    pub fn minimize() { let h = hwnd(); if !h.is_null() { unsafe { ShowWindow(h, SW_MINIMIZE); } } }
    pub fn toggle_maximize() {
        let h = hwnd(); if !h.is_null() { unsafe { ShowWindow(h, if IsZoomed(h) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); } }
    }
    pub fn close() { let h = hwnd(); if !h.is_null() { unsafe { PostMessageW(h, WM_CLOSE, 0, 0); } } }
}
#[cfg(windows)]
pub use imp::{close, drag, install, minimize, toggle_maximize};

#[cfg(not(windows))]
pub fn install() {}
#[cfg(not(windows))]
pub fn drag() {}
#[cfg(not(windows))]
pub fn minimize() {}
#[cfg(not(windows))]
pub fn toggle_maximize() {}
#[cfg(not(windows))]
pub fn close() {}

#[cfg(windows)]
mod imp {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt, sync::atomic::{AtomicIsize, Ordering}, thread, time::Duration};
    use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM, ERROR_ALREADY_EXISTS, CloseHandle};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::Shell::{Shell_NotifyIconW, NOTIFYICONDATAW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    static HWND_VALUE: AtomicIsize = AtomicIsize::new(0);
    static ORIGINAL_WNDPROC: AtomicIsize = AtomicIsize::new(0);
    const TITLE: &str = "ICC — Control Center";
    const CUSTOM_TITLEBAR_HEIGHT: i32 = 42;
    const BUTTONS_REGION_WIDTH: i32 = 116;
    const TRAY_CALLBACK: u32 = WM_APP + 41;
    const TRAY_ID: u32 = 1;
    const EXIT_CALLBACK: u32 = WM_APP + 42;
    const RESTORE_CALLBACK: u32 = WM_APP + 43;
    static INSTANCE_MUTEX: AtomicIsize = AtomicIsize::new(0);
    const MENU_OPEN: i32 = 1001;
    const MENU_EXIT: i32 = 1002;

    fn wide(s: &str) -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() }
    fn hwnd() -> HWND { HWND_VALUE.load(Ordering::SeqCst) as HWND }

    unsafe fn tray_icon(window: HWND, add: bool) {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = window;
        data.uID = TRAY_ID;
        if add {
            data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.uCallbackMessage = TRAY_CALLBACK;
            // Load the ICC icon from this executable's embedded Win32 resources.
            // A null HINSTANCE cannot resolve an application-owned icon resource.
            let module = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            data.hIcon = LoadImageW(module, 1usize as *const u16, IMAGE_ICON, 32, 32, LR_DEFAULTSIZE) as _;
            if data.hIcon.is_null() {
                data.hIcon = LoadImageW(module, 1usize as *const u16, IMAGE_ICON, 16, 16, LR_DEFAULTSIZE) as _;
            }
            if data.hIcon.is_null() { data.hIcon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION); }
            let tip = wide("ICC — iBra Control Center");
            let n = tip.len().min(data.szTip.len());
            data.szTip[..n].copy_from_slice(&tip[..n]);
            Shell_NotifyIconW(NIM_ADD, &data);
        } else {
            Shell_NotifyIconW(NIM_DELETE, &data);
        }
    }

    unsafe fn show_tray_menu(window: HWND) {
        let menu = CreatePopupMenu();
        if menu.is_null() { return; }
        let open = wide("Open ICC");
        let exit = wide("Exit");
        AppendMenuW(menu, MF_STRING, MENU_OPEN as usize, open.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, MENU_EXIT as usize, exit.as_ptr());
        let mut point = POINT { x: 0, y: 0 };
        GetCursorPos(&mut point);
        SetForegroundWindow(window);
        let selected = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, point.x, point.y, 0, window, std::ptr::null());
        DestroyMenu(menu);
        match selected {
            MENU_OPEN => { ShowWindow(window, SW_RESTORE); SetForegroundWindow(window); }
            // Defer exit until TrackPopupMenu has returned to the normal message loop.
            MENU_EXIT => { PostMessageW(window, EXIT_CALLBACK, 0, 0); }
            _ => {}
        }
    }

    unsafe extern "system" fn icc_window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if message == WM_NCHITTEST {
            let packed = lparam as u32;
            let mut point = POINT { x: (packed as u16 as i16) as i32, y: ((packed >> 16) as u16 as i16) as i32 };
            let mut rect: RECT = std::mem::zeroed();
            if GetClientRect(window, &mut rect) != 0 && ScreenToClient(window, &mut point) != 0 {
                if point.y >= 0 && point.y < CUSTOM_TITLEBAR_HEIGHT && point.x >= 0 && point.x < (rect.right - BUTTONS_REGION_WIDTH).max(0) {
                    return HTCAPTION as LRESULT;
                }
            }
        }
        if message == WM_CLOSE {
            // Closing the window keeps ICC alive in the notification area.
            ShowWindow(window, SW_HIDE);
            return 0;
        }
        if message == RESTORE_CALLBACK {
            ShowWindow(window, SW_RESTORE);
            SetForegroundWindow(window);
            return 0;
        }
        if message == EXIT_CALLBACK {
            // Ask Slint's event loop to stop. PostQuitMessage alone does not stop
            // Slint's event loop, and DestroyWindow here can leave the app runtime alive.
            tray_icon(window, false);
            ShowWindow(window, SW_HIDE);
            slint::quit_event_loop();
            return 0;
        }
        if message == TRAY_CALLBACK {
            match lparam as u32 {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => { ShowWindow(window, SW_RESTORE); SetForegroundWindow(window); }
                WM_RBUTTONUP => show_tray_menu(window),
                _ => {}
            }
            return 0;
        }
        if message == WM_DESTROY {
            tray_icon(window, false);
            slint::quit_event_loop();
        }
        let previous = ORIGINAL_WNDPROC.load(Ordering::SeqCst);
        if previous != 0 {
            let proc: WNDPROC = Some(std::mem::transmute(previous));
            CallWindowProcW(proc, window, message, wparam, lparam)
        } else { DefWindowProcW(window, message, wparam, lparam) }
    }

    // A named mutex prevents multiple ICC processes. A second launch asks the
    // existing process to restore its hidden window, then exits immediately.
    pub fn ensure_single_instance() -> bool {
        let name = wide("Local\\ICC_iBra_Control_Center_Single_Instance");
        unsafe {
            let handle = windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 1, name.as_ptr());
            if handle.is_null() { return true; }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let title = wide(TITLE);
                let existing = FindWindowW(std::ptr::null(), title.as_ptr());
                if !existing.is_null() { PostMessageW(existing, RESTORE_CALLBACK, 0, 0); }
                CloseHandle(handle);
                return false;
            }
            INSTANCE_MUTEX.store(handle as isize, Ordering::SeqCst);
            true
        }
    }

    pub fn install() {
        let title = wide(TITLE);
        let _ = thread::Builder::new().name("icc-native-titlebar-tray".into()).spawn(move || {
            for _ in 0..150 {
                let h = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
                if !h.is_null() {
                    unsafe {
                        let style = GetWindowLongPtrW(h, GWL_STYLE);
                        let style = (style & !(WS_CAPTION as isize)) | WS_THICKFRAME as isize | WS_SYSMENU as isize | WS_MINIMIZEBOX as isize | WS_MAXIMIZEBOX as isize;
                        SetWindowLongPtrW(h, GWL_STYLE, style);
                        SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
                        HWND_VALUE.store(h as isize, Ordering::SeqCst);
                        let previous = SetWindowLongPtrW(h, GWLP_WNDPROC, icc_window_proc as usize as isize);
                        if previous != 0 { ORIGINAL_WNDPROC.store(previous, Ordering::SeqCst); }
                        tray_icon(h, true);
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
    }

    pub fn drag() {}
    pub fn minimize() { let h = hwnd(); if !h.is_null() { unsafe { ShowWindow(h, SW_MINIMIZE); } } }
    pub fn toggle_maximize() { let h = hwnd(); if !h.is_null() { unsafe { ShowWindow(h, if IsZoomed(h) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); } } }
    // The custom title-bar X now hides the window; Exit is available from the tray menu.
    pub fn close() { let h = hwnd(); if !h.is_null() { unsafe { ShowWindow(h, SW_HIDE); } } }
}
#[cfg(windows)]
pub use imp::{close, drag, ensure_single_instance, install, minimize, toggle_maximize};
#[cfg(not(windows))]
pub fn install() {}
#[cfg(not(windows))]
pub fn ensure_single_instance() -> bool { true }
#[cfg(not(windows))]
pub fn drag() {}
#[cfg(not(windows))]
pub fn minimize() {}
#[cfg(not(windows))]
pub fn toggle_maximize() {}
#[cfg(not(windows))]
pub fn close() {}

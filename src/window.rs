use std::mem;

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, PAINTSTRUCT,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
            WindowsAndMessaging::{
                CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW,
                DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, HCURSOR,
                IDC_ARROW, LoadCursorW, MSG, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE,
                SetWindowLongPtrW, ShowWindow, TranslateMessage, WM_CREATE, WM_DESTROY,
                WM_NCDESTROY, WM_PAINT, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{PCWSTR, w},
};

use crate::config::{Color, ShieldConfig};

struct PanelState {
    config: ShieldConfig,
}

pub fn enable_per_monitor_v2() -> bool {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_ok() }
}

pub fn colorref(color: Color) -> COLORREF {
    COLORREF((color.red as u32) | ((color.green as u32) << 8) | ((color.blue as u32) << 16))
}

fn arrow_cursor() -> windows::core::Result<HCURSOR> {
    unsafe { LoadCursorW(None, IDC_ARROW) }
}

pub fn run(config: ShieldConfig) -> std::process::ExitCode {
    enable_per_monitor_v2();

    let instance = match unsafe { GetModuleHandleW(PCWSTR::null()) } {
        Ok(instance) => instance,
        Err(_) => return std::process::ExitCode::FAILURE,
    };
    let cursor = match arrow_cursor() {
        Ok(cursor) => cursor,
        Err(_) => return std::process::ExitCode::FAILURE,
    };
    let class_name = w!("PrivacyShield.Panel");
    let class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance.into(),
        hIcon: Default::default(),
        hCursor: cursor,
        hbrBackground: Default::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: class_name,
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        return std::process::ExitCode::FAILURE;
    }

    let mut state = Box::new(PanelState { config });
    let state_ptr = (&mut *state as *mut PanelState).cast();
    mem::forget(state);

    let window = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name,
            w!("Privacy Shield"),
            WS_POPUP,
            config.x,
            config.y,
            config.width,
            config.height,
            None,
            None,
            Some(instance.into()),
            Some(state_ptr),
        )
    };
    let window = match window {
        Ok(window) => window,
        Err(_) => return std::process::ExitCode::FAILURE,
    };
    if window == HWND::default() {
        return std::process::ExitCode::FAILURE;
    }

    unsafe {
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    }

    let mut message = MSG::default();
    loop {
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if result.as_bool() {
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        } else {
            break;
        }
    }

    std::process::ExitCode::SUCCESS
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_CREATE => {
                let create = &*(lparam.0 as *const CREATESTRUCTW);
                let state = create.lpCreateParams as isize;
                SetWindowLongPtrW(window, GWLP_USERDATA, state);
                LRESULT(0)
            }
            WM_PAINT => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                let mut paint = PAINTSTRUCT::default();
                let device = BeginPaint(window, &mut paint);
                if !state.is_null() {
                    let brush = CreateSolidBrush(colorref((*state).config.color));
                    let _ = FillRect(device, &paint.rcPaint, brush);
                    let _ = DeleteObject(brush.into());
                }
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_NCDESTROY => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if !state.is_null() {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    drop(Box::from_raw(state));
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_color_is_converted_to_win32_bgr() {
        assert_eq!(
            colorref(Color {
                red: 0x12,
                green: 0x34,
                blue: 0x56
            })
            .0,
            0x00563412
        );
    }

    #[test]
    fn per_monitor_v2_is_requested_before_window_creation() {
        assert!(enable_per_monitor_v2());
    }

    #[test]
    fn standard_arrow_cursor_can_be_loaded_for_the_panel() {
        assert!(arrow_cursor().is_ok());
    }
}

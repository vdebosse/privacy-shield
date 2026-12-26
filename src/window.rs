use std::mem;

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, PAINTSTRUCT,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
            WindowsAndMessaging::{
                CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW,
                DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, GetWindowRect,
                HCURSOR, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTLEFT, HTRIGHT, HTTOP,
                HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, IDC_SIZEALL, LoadCursorW, MINMAXINFO, MSG,
                PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE, SetCursor, SetWindowLongPtrW,
                ShowWindow, TranslateMessage, WM_CREATE, WM_DESTROY, WM_GETMINMAXINFO,
                WM_NCDESTROY, WM_NCHITTEST, WM_PAINT, WM_SETCURSOR, WNDCLASSW, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{PCWSTR, w},
};

use crate::config::{Color, ShieldConfig};

const RESIZE_BORDER: i32 = 6;
const MIN_PANEL_DIMENSION: i32 = 20;

struct PanelState {
    config: ShieldConfig,
    move_cursor: HCURSOR,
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

fn move_cursor() -> windows::core::Result<HCURSOR> {
    unsafe { LoadCursorW(None, IDC_SIZEALL) }
}

fn uses_move_cursor(lparam: LPARAM) -> bool {
    lparam.0 as u16 as u32 == HTCAPTION
}

fn screen_coordinates(lparam: LPARAM) -> (i32, i32) {
    // WM_NCHITTEST packs virtual-screen coordinates as signed 16-bit values.
    let coordinates = lparam.0 as u32;
    (
        (coordinates as u16 as i16) as i32,
        ((coordinates >> 16) as u16 as i16) as i32,
    )
}

fn hit_test(rect: RECT, x: i32, y: i32) -> Option<u32> {
    if rect.right <= rect.left
        || rect.bottom <= rect.top
        || x < rect.left
        || x >= rect.right
        || y < rect.top
        || y >= rect.bottom
    {
        return None;
    }

    let left = x < rect.left.saturating_add(RESIZE_BORDER);
    let right = x >= rect.right.saturating_sub(RESIZE_BORDER);
    let top = y < rect.top.saturating_add(RESIZE_BORDER);
    let bottom = y >= rect.bottom.saturating_sub(RESIZE_BORDER);

    Some(match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, _, _, _) => HTLEFT,
        (_, true, _, _) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ => HTCAPTION,
    })
}

fn set_minimum_track_size(info: &mut MINMAXINFO) {
    info.ptMinTrackSize.x = MIN_PANEL_DIMENSION;
    info.ptMinTrackSize.y = MIN_PANEL_DIMENSION;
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
    let move_cursor = match move_cursor() {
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

    let mut state = Box::new(PanelState {
        config,
        move_cursor,
    });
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
            WM_NCHITTEST => {
                let mut rect = RECT::default();
                if GetWindowRect(window, &mut rect).is_ok() {
                    let (x, y) = screen_coordinates(lparam);
                    if let Some(hit) = hit_test(rect, x, y) {
                        return LRESULT(hit as isize);
                    }
                }
                DefWindowProcW(window, message, wparam, lparam)
            }
            WM_SETCURSOR if uses_move_cursor(lparam) => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if !state.is_null() {
                    let _ = SetCursor(Some((*state).move_cursor));
                    LRESULT(1)
                } else {
                    DefWindowProcW(window, message, wparam, lparam)
                }
            }
            WM_GETMINMAXINFO => {
                let info = lparam.0 as *mut MINMAXINFO;
                if !info.is_null() {
                    set_minimum_track_size(&mut *info);
                    LRESULT(0)
                } else {
                    DefWindowProcW(window, message, wparam, lparam)
                }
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

    #[test]
    fn standard_move_cursor_can_be_loaded_for_panel_dragging() {
        assert!(move_cursor().is_ok());
    }

    #[test]
    fn move_cursor_is_selected_only_for_caption_hits() {
        assert!(uses_move_cursor(LPARAM(HTCAPTION as isize)));
        assert!(!uses_move_cursor(LPARAM(HTLEFT as isize)));
    }

    #[test]
    fn signed_screen_coordinates_preserve_negative_virtual_desktop_positions() {
        let x = -1600_i16 as u16 as u32;
        let y = -240_i16 as u16 as u32;
        let lparam = LPARAM(((y << 16) | x) as isize);

        assert_eq!(screen_coordinates(lparam), (-1600, -240));
    }

    #[test]
    fn hit_testing_covers_all_resize_zones_and_panel_interior() {
        let rect = RECT {
            left: -100,
            top: -50,
            right: 100,
            bottom: 150,
        };
        let cases = [
            ((-100, -50), HTTOPLEFT),
            ((0, -50), HTTOP),
            ((99, -50), HTTOPRIGHT),
            ((-100, 0), HTLEFT),
            ((99, 0), HTRIGHT),
            ((-100, 149), HTBOTTOMLEFT),
            ((0, 149), HTBOTTOM),
            ((99, 149), HTBOTTOMRIGHT),
            ((0, 0), HTCAPTION),
        ];

        for ((x, y), expected) in cases {
            assert_eq!(hit_test(rect, x, y), Some(expected), "point ({x}, {y})");
        }

        assert_eq!(hit_test(rect, -101, 0), None);
        assert_eq!(hit_test(rect, 100, 0), None);
        assert_eq!(hit_test(rect, 0, 150), None);
    }

    #[test]
    fn resize_zone_uses_six_physical_pixels() {
        let rect = RECT {
            left: -100,
            top: -50,
            right: 100,
            bottom: 150,
        };

        assert_eq!(hit_test(rect, -95, 0), Some(HTLEFT));
        assert_eq!(hit_test(rect, -94, 0), Some(HTCAPTION));
        assert_eq!(hit_test(rect, 0, -45), Some(HTTOP));
        assert_eq!(hit_test(rect, 0, -44), Some(HTCAPTION));
    }

    #[test]
    fn native_resize_minimum_is_twenty_by_twenty_pixels() {
        let mut info = MINMAXINFO::default();

        set_minimum_track_size(&mut info);

        assert_eq!(info.ptMinTrackSize.x, 20);
        assert_eq!(info.ptMinTrackSize.y, 20);
    }
}

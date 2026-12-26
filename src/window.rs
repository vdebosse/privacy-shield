use std::mem;

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, ClientToScreen, CreateSolidBrush, DeleteObject, EndPaint, FillRect,
            FrameRect, HDC, InvalidateRect, PAINTSTRUCT, UpdateWindow,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::Dialogs::{
                CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW, CommDlgExtendedError,
            },
            HiDpi::{
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
                SetProcessDpiAwarenessContext,
            },
            Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
            WindowsAndMessaging::{
                AppendMenuW, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreatePopupMenu,
                CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW,
                GWLP_USERDATA, GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW,
                GetWindowRect, HCURSOR, HMENU, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION,
                HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, HWND_NOTOPMOST,
                HWND_TOPMOST, IDC_ARROW, IDC_SIZEALL, LoadCursorW, MF_SEPARATOR, MF_STRING,
                MINMAXINFO, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE,
                SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetCursor, SetWindowLongPtrW,
                SetWindowPos, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
                TrackPopupMenu, TranslateMessage, WM_CAPTURECHANGED, WM_CLOSE, WM_CONTEXTMENU,
                WM_CREATE, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_LBUTTONDOWN,
                WM_LBUTTONUP, WM_NCDESTROY, WM_NCHITTEST, WM_PAINT, WM_SETCURSOR, WNDCLASSW,
                WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{PCWSTR, w},
};

use crate::{
    config::{Color, NAMED_COLORS, ShieldConfig},
    locale::Language,
    output,
};

const RESIZE_BORDER: i32 = 6;
const BUTTON_SIZE: i32 = 40;
const BUTTON_MARGIN: i32 = 8;
const BUTTON_GAP: i32 = 8;
const COLOR_MENU_FIRST_ID: u32 = 100;
const CUSTOM_COLOR_MENU_ID: u32 = 200;
const CLOSE_MENU_ID: u32 = 201;

struct PanelState {
    config: ShieldConfig,
    move_cursor: HCURSOR,
    language: Language,
    custom_colors: [COLORREF; 16],
    pressed_button: Option<PanelButton>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PanelButton {
    Menu,
    Close,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MenuCommand {
    Color(Color),
    CustomColor,
    Close,
}

pub fn enable_per_monitor_v2() -> bool {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_ok() }
}

pub fn colorref(color: Color) -> COLORREF {
    COLORREF((color.red as u32) | ((color.green as u32) << 8) | ((color.blue as u32) << 16))
}

fn color_from_colorref(color: COLORREF) -> Color {
    Color {
        red: color.0 as u8,
        green: (color.0 >> 8) as u8,
        blue: (color.0 >> 16) as u8,
    }
}

fn custom_color_choice(accepted: bool, color: COLORREF) -> Option<Color> {
    accepted.then(|| color_from_colorref(color))
}

fn menu_command(command_id: u32) -> Option<MenuCommand> {
    if command_id == CUSTOM_COLOR_MENU_ID {
        Some(MenuCommand::CustomColor)
    } else if command_id == CLOSE_MENU_ID {
        Some(MenuCommand::Close)
    } else {
        let index = command_id.checked_sub(COLOR_MENU_FIRST_ID)? as usize;
        NAMED_COLORS
            .get(index)
            .map(|(_, color)| MenuCommand::Color(*color))
    }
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

fn scale(value: i32, dpi: u32) -> i32 {
    ((i64::from(value) * i64::from(dpi) + 48) / 96) as i32
}

fn button_rects(width: i32, dpi: u32) -> (RECT, RECT) {
    let size = scale(BUTTON_SIZE, dpi);
    let margin = scale(BUTTON_MARGIN, dpi);
    let gap = scale(BUTTON_GAP, dpi);
    let right = width - margin;
    let close = RECT {
        left: right - size,
        top: margin,
        right,
        bottom: margin + size,
    };
    let menu = RECT {
        left: close.left - gap - size,
        top: margin,
        right: close.left - gap,
        bottom: margin + size,
    };
    (menu, close)
}

fn minimum_size(dpi: u32) -> (i32, i32) {
    let size = scale(BUTTON_SIZE, dpi);
    let margin = scale(BUTTON_MARGIN, dpi);
    (
        2 * size + 2 * margin + scale(BUTTON_GAP, dpi),
        size + 2 * margin,
    )
}

fn clamped_size(width: i32, height: i32, dpi: u32) -> (i32, i32) {
    let (min_width, min_height) = minimum_size(dpi);
    (width.max(min_width), height.max(min_height))
}

fn button_at(width: i32, x: i32, y: i32, dpi: u32) -> Option<PanelButton> {
    let (menu, close) = button_rects(width, dpi);
    let contains =
        |rect: RECT| x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom;
    if contains(menu) {
        Some(PanelButton::Menu)
    } else if contains(close) {
        Some(PanelButton::Close)
    } else {
        None
    }
}

fn hit_test(rect: RECT, x: i32, y: i32, dpi: u32) -> Option<u32> {
    if rect.right <= rect.left
        || rect.bottom <= rect.top
        || x < rect.left
        || x >= rect.right
        || y < rect.top
        || y >= rect.bottom
    {
        return None;
    }

    if button_at(rect.right - rect.left, x - rect.left, y - rect.top, dpi).is_some() {
        return Some(HTCLIENT);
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

fn set_minimum_track_size(info: &mut MINMAXINFO, dpi: u32) {
    let (width, height) = minimum_size(dpi);
    info.ptMinTrackSize.x = width;
    info.ptMinTrackSize.y = height;
}

fn control_color(color: Color) -> COLORREF {
    let luminance =
        u32::from(color.red) * 299 + u32::from(color.green) * 587 + u32::from(color.blue) * 114;
    let target: u32 = if luminance >= 128_000 { 0 } else { 255 };
    let blend = |component: u8| ((u32::from(component) * 55 + target * 45) / 100) as u8;
    colorref(Color {
        red: blend(color.red),
        green: blend(color.green),
        blue: blend(color.blue),
    })
}

fn paint_buttons(device: HDC, width: i32, dpi: u32, color: Color) {
    unsafe {
        let brush = CreateSolidBrush(control_color(color));
        let (menu, close) = button_rects(width, dpi);
        let _ = FrameRect(device, &menu, brush);
        let _ = FrameRect(device, &close, brush);
        let dot = scale(2, dpi).max(1);
        let spacing = scale(5, dpi);
        let mid_x = (menu.left + menu.right) / 2;
        let mid_y = (menu.top + menu.bottom) / 2;
        for offset in [-spacing, 0, spacing] {
            let dot_rect = RECT {
                left: mid_x + offset - dot / 2,
                top: mid_y - dot / 2,
                right: mid_x + offset - dot / 2 + dot,
                bottom: mid_y - dot / 2 + dot,
            };
            let _ = FillRect(device, &dot_rect, brush);
        }
        let center_x = (close.left + close.right) / 2;
        let center_y = (close.top + close.bottom) / 2;
        let half = scale(6, dpi);
        for offset in -half..=half {
            for y in [center_y + offset, center_y - offset] {
                let pixel = RECT {
                    left: center_x + offset,
                    top: y,
                    right: center_x + offset + 1,
                    bottom: y + 1,
                };
                let _ = FillRect(device, &pixel, brush);
            }
        }
        let _ = DeleteObject(brush.into());
    }
}

fn append_menu_item(menu: HMENU, id: usize, label: &str) -> windows::core::Result<()> {
    let label: Vec<u16> = label.encode_utf16().chain([0]).collect();
    unsafe { AppendMenuW(menu, MF_STRING, id, PCWSTR(label.as_ptr())) }
}

fn show_context_menu(
    window: HWND,
    language: Language,
    x: i32,
    y: i32,
) -> windows::core::Result<Option<MenuCommand>> {
    let menu = unsafe { CreatePopupMenu() }?;
    let result: windows::core::Result<Option<MenuCommand>> = unsafe {
        (|| {
            for (index, label) in language.palette_names().iter().enumerate() {
                append_menu_item(menu, (COLOR_MENU_FIRST_ID as usize) + index, label)?;
            }
            append_menu_item(
                menu,
                CUSTOM_COLOR_MENU_ID as usize,
                language.custom_color_label(),
            )?;
            AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
            append_menu_item(menu, CLOSE_MENU_ID as usize, language.close_label())?;

            let z_order_flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
            SetWindowPos(window, Some(HWND_NOTOPMOST), 0, 0, 0, 0, z_order_flags)?;
            let selected = TrackPopupMenu(
                menu,
                TPM_NONOTIFY | TPM_RETURNCMD | TPM_RIGHTBUTTON,
                x,
                y,
                Some(0),
                window,
                None,
            )
            .0 as u32;
            SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, z_order_flags)?;
            Ok(menu_command(selected))
        })()
    };
    let destroy_result = unsafe { DestroyMenu(menu) };
    match (result, destroy_result) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(command), Ok(())) => Ok(command),
    }
}

fn context_menu_position(lparam: LPARAM) -> windows::core::Result<(i32, i32)> {
    let (x, y) = screen_coordinates(lparam);
    if x == -1 && y == -1 {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }?;
        Ok((point.x, point.y))
    } else {
        Ok((x, y))
    }
}

fn custom_color_dialog(
    window: HWND,
    color: Color,
    custom_colors: &mut [COLORREF; 16],
) -> Result<Option<Color>, u32> {
    let mut chooser = CHOOSECOLORW {
        lStructSize: mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: window,
        rgbResult: colorref(color),
        lpCustColors: custom_colors.as_mut_ptr(),
        Flags: CC_FULLOPEN | CC_RGBINIT,
        ..Default::default()
    };
    let accepted = unsafe { ChooseColorW(&mut chooser) }.as_bool();
    if accepted {
        Ok(custom_color_choice(true, chooser.rgbResult))
    } else {
        let error = unsafe { CommDlgExtendedError() }.0;
        if error == 0 { Ok(None) } else { Err(error) }
    }
}

fn repaint_panel(window: HWND, color: Color, language: Language) {
    let state = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *mut PanelState;
    if state.is_null() {
        return;
    }
    unsafe { (*state).config.color = color };
    let invalidated = unsafe { InvalidateRect(Some(window), None, true) }.as_bool();
    let updated = invalidated && unsafe { UpdateWindow(window) }.as_bool();
    if !updated {
        report_error(language.repaint_error());
    }
}

fn report_error(message: &str) {
    if let Err(error) = output::show(message, true, false) {
        eprintln!("{message} ({error})");
    }
}

pub fn run(config: ShieldConfig, language: Language) -> std::process::ExitCode {
    enable_per_monitor_v2();
    let (initial_width, initial_height) = clamped_size(config.width, config.height, 96);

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
        language,
        custom_colors: [COLORREF(0); 16],
        pressed_button: None,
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
            initial_width,
            initial_height,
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
        let (width, height) =
            clamped_size(config.width, config.height, GetDpiForWindow(window).max(96));
        if SetWindowPos(
            window,
            None,
            0,
            0,
            width,
            height,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER,
        )
        .is_err()
        {
            report_error(language.repaint_error());
            let _ = DestroyWindow(window);
            return std::process::ExitCode::FAILURE;
        }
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
                    let mut rect = RECT::default();
                    if GetClientRect(window, &mut rect).is_ok() {
                        paint_buttons(
                            device,
                            rect.right,
                            GetDpiForWindow(window).max(96),
                            (*state).config.color,
                        );
                    }
                }
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            WM_NCHITTEST => {
                let mut rect = RECT::default();
                if GetWindowRect(window, &mut rect).is_ok() {
                    let (x, y) = screen_coordinates(lparam);
                    if let Some(hit) = hit_test(rect, x, y, GetDpiForWindow(window).max(96)) {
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
            WM_LBUTTONDOWN => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                let mut rect = RECT::default();
                if !state.is_null() && GetClientRect(window, &mut rect).is_ok() {
                    let (x, y) = screen_coordinates(lparam);
                    (*state).pressed_button =
                        button_at(rect.right, x, y, GetDpiForWindow(window).max(96));
                    if (*state).pressed_button.is_some() {
                        let _ = SetCapture(window);
                        if GetCapture() != window {
                            (*state).pressed_button = None;
                            report_error((*state).language.menu_error());
                        }
                    }
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if !state.is_null() {
                    (*state).pressed_button = None;
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if !state.is_null() {
                    let pressed = (*state).pressed_button.take();
                    let language = (*state).language;
                    let mut rect = RECT::default();
                    let (x, y) = screen_coordinates(lparam);
                    let released = if GetClientRect(window, &mut rect).is_ok() {
                        button_at(rect.right, x, y, GetDpiForWindow(window).max(96))
                    } else {
                        None
                    };
                    if GetCapture() == window && ReleaseCapture().is_err() {
                        report_error(language.menu_error());
                        return LRESULT(0);
                    }
                    if pressed.is_some() && pressed == released {
                        match pressed {
                            Some(PanelButton::Menu) => {
                                let (menu, _) =
                                    button_rects(rect.right, GetDpiForWindow(window).max(96));
                                let mut point = POINT {
                                    x: menu.left,
                                    y: menu.bottom,
                                };
                                if !ClientToScreen(window, &mut point).as_bool() {
                                    report_error(language.menu_error());
                                } else {
                                    let packed =
                                        (point.x as u16 as u32) | ((point.y as u16 as u32) << 16);
                                    if PostMessageW(
                                        Some(window),
                                        WM_CONTEXTMENU,
                                        WPARAM(window.0 as usize),
                                        LPARAM(packed as isize),
                                    )
                                    .is_err()
                                    {
                                        report_error(language.menu_error());
                                    }
                                }
                            }
                            Some(PanelButton::Close) => {
                                if PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0))
                                    .is_err()
                                {
                                    report_error(language.close_error());
                                }
                            }
                            None => {}
                        }
                    }
                }
                LRESULT(0)
            }
            WM_CONTEXTMENU => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if state.is_null() {
                    return DefWindowProcW(window, message, wparam, lparam);
                }

                let language = (*state).language;
                let menu_result = context_menu_position(lparam)
                    .and_then(|(x, y)| show_context_menu(window, language, x, y));
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if state.is_null() {
                    return LRESULT(0);
                }
                match menu_result {
                    Ok(Some(MenuCommand::Color(color))) => {
                        repaint_panel(window, color, language);
                    }
                    Ok(Some(MenuCommand::CustomColor)) => {
                        let mut custom_colors = (*state).custom_colors;
                        let current_color = (*state).config.color;
                        let result = custom_color_dialog(window, current_color, &mut custom_colors);
                        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                        if state.is_null() {
                            return LRESULT(0);
                        }
                        (*state).custom_colors = custom_colors;
                        match result {
                            Ok(Some(color)) => repaint_panel(window, color, language),
                            Ok(None) => {}
                            Err(error) => report_error(&format!(
                                "{} (0x{error:08X})",
                                language.custom_color_error()
                            )),
                        }
                    }
                    Ok(Some(MenuCommand::Close)) => {
                        if let Err(error) = DestroyWindow(window) {
                            report_error(&format!("{} ({error})", language.close_error()));
                        }
                    }
                    Ok(None) => {}
                    Err(error) => report_error(&format!("{} ({error})", language.menu_error())),
                }
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                let info = lparam.0 as *mut MINMAXINFO;
                if !info.is_null() {
                    set_minimum_track_size(&mut *info, GetDpiForWindow(window).max(96));
                    LRESULT(0)
                } else {
                    DefWindowProcW(window, message, wparam, lparam)
                }
            }
            WM_DPICHANGED => {
                let suggested = lparam.0 as *const RECT;
                if !suggested.is_null() {
                    let suggested = *suggested;
                    let dpi = (wparam.0 as u16 as u32).max(96);
                    let (width, height) = minimum_size(dpi);
                    if SetWindowPos(
                        window,
                        None,
                        suggested.left,
                        suggested.top,
                        (suggested.right - suggested.left).max(width),
                        (suggested.bottom - suggested.top).max(height),
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    )
                    .is_err()
                    {
                        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                        if !state.is_null() {
                            report_error((*state).language.repaint_error());
                        }
                    }
                }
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
    fn custom_color_choice_preserves_color_on_cancel() {
        let selected = COLORREF(0x00563412);
        assert_eq!(custom_color_choice(false, selected), None);
        assert_eq!(
            custom_color_choice(true, selected),
            Some(Color {
                red: 0x12,
                green: 0x34,
                blue: 0x56,
            })
        );
    }

    #[test]
    fn palette_menu_commands_use_the_shared_named_colors() {
        for (index, (_, color)) in NAMED_COLORS.iter().enumerate() {
            assert_eq!(
                menu_command(COLOR_MENU_FIRST_ID + index as u32),
                Some(MenuCommand::Color(*color))
            );
        }
        assert_eq!(
            menu_command(CUSTOM_COLOR_MENU_ID),
            Some(MenuCommand::CustomColor)
        );
        assert_eq!(menu_command(CLOSE_MENU_ID), Some(MenuCommand::Close));
        assert_eq!(menu_command(0), None);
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
            assert_eq!(hit_test(rect, x, y, 96), Some(expected), "point ({x}, {y})");
        }

        assert_eq!(hit_test(rect, -101, 0, 96), None);
        assert_eq!(hit_test(rect, 100, 0, 96), None);
        assert_eq!(hit_test(rect, 0, 150, 96), None);
    }

    #[test]
    fn resize_zone_uses_six_physical_pixels() {
        let rect = RECT {
            left: -100,
            top: -50,
            right: 100,
            bottom: 150,
        };

        assert_eq!(hit_test(rect, -95, 0, 96), Some(HTLEFT));
        assert_eq!(hit_test(rect, -94, 0, 96), Some(HTCAPTION));
        assert_eq!(hit_test(rect, 0, -45, 96), Some(HTTOP));
        assert_eq!(hit_test(rect, 0, -44, 96), Some(HTCAPTION));
    }

    #[test]
    fn minimum_sizes_fit_both_buttons_at_multiple_dpis() {
        let mut info = MINMAXINFO::default();

        for dpi in [96, 144, 192] {
            set_minimum_track_size(&mut info, dpi);
            let (width, height) = minimum_size(dpi);
            assert_eq!(
                (info.ptMinTrackSize.x, info.ptMinTrackSize.y),
                (width, height)
            );
            let (menu, close) = button_rects(width, dpi);
            assert!(menu.left >= RESIZE_BORDER);
            assert!(close.right <= width - RESIZE_BORDER);
            assert!(close.bottom <= height - RESIZE_BORDER);
            assert!(menu.right < close.left);
        }
        assert_eq!(minimum_size(96), (104, 56));
        assert_eq!(clamped_size(1, 20, 96), (104, 56));
        assert_eq!(clamped_size(200, 30, 96), (200, 56));
        assert_eq!(clamped_size(200, 200, 144), (200, 200));
    }

    #[test]
    fn buttons_are_client_hits_and_do_not_steal_drag_or_resize() {
        let rect = RECT {
            left: -150,
            top: -50,
            right: -46,
            bottom: 6,
        };
        assert_eq!(button_at(104, 10, 10, 96), Some(PanelButton::Menu));
        assert_eq!(button_at(104, 60, 10, 96), Some(PanelButton::Close));
        assert_eq!(button_at(104, 48, 10, 96), None);
        assert_eq!(hit_test(rect, -140, -40, 96), Some(HTCLIENT));
        assert_eq!(hit_test(rect, -90, -40, 96), Some(HTCLIENT));
        assert_eq!(hit_test(rect, -102, -40, 96), Some(HTCAPTION));
        assert_eq!(hit_test(rect, -47, -49, 96), Some(HTTOPRIGHT));
    }

    #[test]
    fn control_color_contrasts_with_light_and_dark_panels() {
        let black = Color {
            red: 0,
            green: 0,
            blue: 0,
        };
        let white = Color {
            red: 255,
            green: 255,
            blue: 255,
        };
        assert_ne!(control_color(black), colorref(black));
        assert_ne!(control_color(white), colorref(white));
    }
}

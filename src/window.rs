use std::{
    mem,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{
            COLORREF, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SetLastError,
            WIN32_ERROR, WPARAM,
        },
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, COLOR_MENUTEXT, ClientToScreen,
            CreateDIBSection, CreateSolidBrush, DIB_RGB_COLORS, DeleteObject, EndPaint, FillRect,
            FrameRect, GetMonitorInfoW, GetSysColor, HBITMAP, HDC, InvalidateRect,
            MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect, PAINTSTRUCT, UpdateWindow,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{
                Dialogs::{
                    CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW, CommDlgExtendedError,
                },
                TASKDIALOG_NOTIFICATIONS, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TDCBF_OK_BUTTON,
                TDF_ENABLE_HYPERLINKS, TDF_USE_HICON_MAIN, TDN_HYPERLINK_CLICKED,
                TaskDialogIndirect, WM_MOUSELEAVE,
            },
            HiDpi::{
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
                SetProcessDpiAwarenessContext,
            },
            Input::KeyboardAndMouse::{
                GetCapture, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
                TrackMouseEvent,
            },
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                AppendMenuW, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CreatePopupMenu,
                CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW,
                GWLP_USERDATA, GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW,
                GetWindowRect, HCURSOR, HMENU, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION,
                HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, HWND_NOTOPMOST,
                HWND_TOPMOST, IDC_ARROW, IDC_SIZEALL, KillTimer, LoadCursorW, LoadIconW,
                MB_ICONERROR, MB_OK, MENUITEMINFOW, MF_CHECKED, MF_SEPARATOR, MF_STRING,
                MIIM_BITMAP, MINMAXINFO, MSG, MessageBoxW, PostMessageW, PostQuitMessage,
                RegisterClassW, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE,
                SWP_NOSIZE, SWP_NOZORDER, SetCursor, SetMenuItemInfoW, SetTimer, SetWindowLongPtrW,
                SetWindowPos, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
                TrackPopupMenu, TranslateMessage, WM_APP, WM_CAPTURECHANGED, WM_CLOSE,
                WM_CONTEXTMENU, WM_CREATE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED,
                WM_EXITSIZEMOVE, WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
                WM_NCDESTROY, WM_NCHITTEST, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_PAINT,
                WM_SETCURSOR, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WindowFromPoint,
            },
        },
    },
    core::{BOOL, HRESULT, PCWSTR, w},
};

use crate::{
    config::{Color, NAMED_COLORS, ShieldConfig},
    locale::Language,
    output, shortcut,
};

const RESIZE_BORDER: i32 = 6;
const BUTTON_SIZE: i32 = 40;
const BUTTON_MARGIN: i32 = 8;
const BUTTON_GAP: i32 = 8;
const COLOR_MENU_FIRST_ID: u32 = 100;
const CUSTOM_COLOR_MENU_ID: u32 = 200;
const CLOSE_MENU_ID: u32 = 201;
const EXPORT_MENU_ID: u32 = 202;
const LOCK_MENU_ID: u32 = 203;
const ABOUT_MENU_ID: u32 = 204;
const REPOSITORY_URL: &str = "https://github.com/vdebosse/privacy-shield";
const WM_OPEN_PANEL_MENU: u32 = WM_APP + 1;
const FADE_TIMER_ID: usize = 1;
const FADE_INTERVAL_MS: u32 = 16;
const FADE_DURATION: Duration = Duration::from_millis(200);

struct PanelState {
    config: ShieldConfig,
    move_cursor: HCURSOR,
    language: Language,
    custom_colors: [COLORREF; 16],
    pressed_button: Option<PanelButton>,
    fade: ControlFade,
    locked: bool,
}

struct ControlFade {
    start: Instant,
    from: u8,
    target: u8,
    timer_active: bool,
    disabled: bool,
}

impl ControlFade {
    fn new(now: Instant) -> Self {
        Self {
            start: now,
            from: 0,
            target: 0,
            timer_active: false,
            disabled: false,
        }
    }

    fn level(&self, now: Instant) -> u8 {
        let elapsed = now.saturating_duration_since(self.start).min(FADE_DURATION);
        let change = i32::from(self.target) - i32::from(self.from);
        (i32::from(self.from)
            + change * elapsed.as_millis() as i32 / FADE_DURATION.as_millis() as i32) as u8
    }

    fn set_hovered(&mut self, hovered: bool, now: Instant) -> bool {
        let target = if hovered { 100 } else { 0 };
        if self.target == target {
            return false;
        }
        self.from = self.level(now);
        self.start = now;
        self.target = target;
        true
    }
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
    ExportShortcut,
    ToggleLock,
    About,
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
    } else if command_id == EXPORT_MENU_ID {
        Some(MenuCommand::ExportShortcut)
    } else if command_id == LOCK_MENU_ID {
        Some(MenuCommand::ToggleLock)
    } else if command_id == ABOUT_MENU_ID {
        Some(MenuCommand::About)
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

fn clamp_rect_to_visible_work_area(rect: RECT, work_area: RECT) -> RECT {
    let work_width = (work_area.right - work_area.left).max(1);
    let work_height = (work_area.bottom - work_area.top).max(1);
    let width = (rect.right - rect.left).clamp(1, work_width);
    let height = (rect.bottom - rect.top).clamp(1, work_height);
    let left = rect.left.clamp(work_area.left, work_area.right - width);
    let top = rect.top.clamp(work_area.top, work_area.bottom - height);

    RECT {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn reposition_window_on_visible_monitor(window: HWND) -> windows::core::Result<()> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window, &mut rect) }?;

    let monitor = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_invalid() {
        return Ok(());
    }

    let mut monitor_info = MONITORINFO {
        cbSize: mem::size_of::<MONITORINFO>() as u32,
        ..unsafe { mem::zeroed() }
    };
    if unsafe { GetMonitorInfoW(monitor, &mut monitor_info) }.0 == 0 {
        return Err(windows::core::Error::from_thread());
    }

    let clamped = clamp_rect_to_visible_work_area(rect, monitor_info.rcWork);
    unsafe {
        SetWindowPos(
            window,
            None,
            clamped.left,
            clamped.top,
            clamped.right - clamped.left,
            clamped.bottom - clamped.top,
            SWP_NOACTIVATE,
        )
    }
    .map(|_| ())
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

fn panel_hit_test(rect: RECT, x: i32, y: i32, dpi: u32, locked: bool) -> Option<u32> {
    hit_test(rect, x, y, dpi).map(|hit| if locked { HTCLIENT } else { hit })
}

fn set_minimum_track_size(info: &mut MINMAXINFO, dpi: u32) {
    let (width, height) = minimum_size(dpi);
    info.ptMinTrackSize.x = width;
    info.ptMinTrackSize.y = height;
}

fn control_color(color: Color, level: u8) -> COLORREF {
    let luminance =
        u32::from(color.red) * 299 + u32::from(color.green) * 587 + u32::from(color.blue) * 114;
    let target: u32 = if luminance >= 128_000 { 0 } else { 255 };
    let contrast = 20 + (45 * u32::from(level.min(100)) + 50) / 100;
    let blend =
        |component: u8| ((u32::from(component) * (100 - contrast) + target * contrast) / 100) as u8;
    colorref(Color {
        red: blend(color.red),
        green: blend(color.green),
        blue: blend(color.blue),
    })
}

fn paint_buttons(device: HDC, width: i32, dpi: u32, color: Color, level: u8) {
    unsafe {
        let brush = CreateSolidBrush(control_color(color, level));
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

fn update_control_hover(
    window: HWND,
    state: &mut PanelState,
    nonclient: Option<bool>,
) -> windows::core::Result<()> {
    if state.fade.disabled {
        return Ok(());
    }
    if let Some(nonclient) = nonclient {
        let mut tracking = TRACKMOUSEEVENT {
            cbSize: mem::size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: if nonclient {
                TME_LEAVE | TME_NONCLIENT
            } else {
                TME_LEAVE
            },
            hwndTrack: window,
            ..Default::default()
        };
        unsafe { TrackMouseEvent(&mut tracking) }?;
    }
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }?;
    let hovered = unsafe { WindowFromPoint(point) } == window;
    let now = Instant::now();
    if state.fade.set_hovered(hovered, now)
        && !state.fade.timer_active
        && state.fade.from != state.fade.target
    {
        if unsafe { SetTimer(Some(window), FADE_TIMER_ID, FADE_INTERVAL_MS, None) } == 0 {
            return Err(windows::core::Error::from_thread());
        }
        state.fade.timer_active = true;
    }
    Ok(())
}

fn tick_control_fade(window: HWND, state: &mut PanelState) -> windows::core::Result<()> {
    if state.fade.disabled || !state.fade.timer_active {
        return Ok(());
    }
    let mut rect = RECT::default();
    unsafe { GetClientRect(window, &mut rect) }?;
    let (menu, close) = button_rects(rect.right, unsafe { GetDpiForWindow(window) }.max(96));
    let controls = RECT {
        left: menu.left,
        top: menu.top,
        right: close.right,
        bottom: close.bottom,
    };
    if !unsafe { InvalidateRect(Some(window), Some(&controls), false) }.as_bool() {
        return Err(windows::core::Error::from_thread());
    }
    if state.fade.level(Instant::now()) == state.fade.target {
        unsafe { KillTimer(Some(window), FADE_TIMER_ID) }?;
        state.fade.timer_active = false;
    }
    Ok(())
}

fn disable_control_fade(
    window: HWND,
    state: &mut PanelState,
    error: windows::core::Error,
) -> String {
    state.fade.disabled = true;
    let cleanup = if state.fade.timer_active {
        unsafe { KillTimer(Some(window), FADE_TIMER_ID) }.err()
    } else {
        None
    };
    state.fade.timer_active = false;
    let message = format!("{} ({error})", state.language.control_fade_error());
    match cleanup {
        Some(cleanup) => format!("{message} ({cleanup})"),
        None => message,
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[derive(Clone, Copy)]
enum MenuIcon {
    Swatch(Color),
    Palette,
    Export,
    Lock(bool),
    About,
    Close,
}

fn menu_icon_pixels(icon: MenuIcon, dpi: u32, foreground: Color) -> Vec<u32> {
    let pattern: [&[u8; 12]; 12] = match icon {
        MenuIcon::Swatch(_) => [
            b"            ",
            b" ########## ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" #cccccccc# ",
            b" ########## ",
            b"            ",
        ],
        MenuIcon::Palette => [
            b"   ######   ",
            b"  #      #  ",
            b" #  #  #  # ",
            b" #        # ",
            b" # #      # ",
            b" #        # ",
            b" #   ###  # ",
            b"  #  # # #  ",
            b"   ###  #   ",
            b"            ",
            b"            ",
            b"            ",
        ],
        MenuIcon::Export => [
            b" #########  ",
            b" #  #### ## ",
            b" #  #  #  # ",
            b" #  ####  # ",
            b" #        # ",
            b" # ###### # ",
            b" # #    # # ",
            b" # #    # # ",
            b" # #    # # ",
            b" # ###### # ",
            b" ########## ",
            b"            ",
        ],
        MenuIcon::Lock(true) => [
            b"    ####    ",
            b"   #    #   ",
            b"   #    #   ",
            b"   #    #   ",
            b"  ########  ",
            b"  #      #  ",
            b"  #  ##  #  ",
            b"  #  ##  #  ",
            b"  #      #  ",
            b"  ########  ",
            b"            ",
            b"            ",
        ],
        MenuIcon::Lock(false) => [
            b"    ####    ",
            b"   #    #   ",
            b"   #        ",
            b"   #        ",
            b"  ########  ",
            b"  #      #  ",
            b"  #  ##  #  ",
            b"  #  ##  #  ",
            b"  #      #  ",
            b"  ########  ",
            b"            ",
            b"            ",
        ],
        MenuIcon::About => [
            b"    ####    ",
            b"   #    #   ",
            b"        #   ",
            b"       #    ",
            b"      #     ",
            b"     #      ",
            b"     #      ",
            b"            ",
            b"     #      ",
            b"     #      ",
            b"            ",
            b"            ",
        ],
        MenuIcon::Close => [
            b"            ",
            b" #        # ",
            b"  #      #  ",
            b"   #    #   ",
            b"    #  #    ",
            b"     ##     ",
            b"     ##     ",
            b"    #  #    ",
            b"   #    #   ",
            b"  #      #  ",
            b" #        # ",
            b"            ",
        ],
    };
    let opaque = |color: Color| {
        0xff00_0000
            | (u32::from(color.red) << 16)
            | (u32::from(color.green) << 8)
            | u32::from(color.blue)
    };
    let swatch = match icon {
        MenuIcon::Swatch(color) => opaque(color),
        _ => opaque(foreground),
    };
    let size = scale(16, dpi).max(1) as usize;
    let mut pixels = vec![0; size * size];
    for y in 0..size {
        for x in 0..size {
            let source_x = x * 16 / size;
            let source_y = y * 16 / size;
            if (2..14).contains(&source_x) && (2..14).contains(&source_y) {
                pixels[y * size + x] = match pattern[source_y - 2][source_x - 2] {
                    b'#' => opaque(foreground),
                    b'c' => swatch,
                    _ => 0,
                };
            }
        }
    }
    pixels
}

fn add_menu_icon(
    menu: HMENU,
    id: u32,
    icon: MenuIcon,
    dpi: u32,
    bitmaps: &mut Vec<HBITMAP>,
) -> windows::core::Result<()> {
    let size = scale(16, dpi).max(1);
    let foreground = color_from_colorref(COLORREF(unsafe { GetSysColor(COLOR_MENUTEXT) }));
    let pixels = menu_icon_pixels(icon, dpi, foreground);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            // A negative height makes the DIB top-down, matching the pixel buffer.
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bitmap = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }?;
    // Menus do not own item bitmaps; keep them alive until the popup is destroyed.
    bitmaps.push(bitmap);
    if bits.is_null() {
        return Err(windows::core::Error::new(
            HRESULT(0x80004005u32 as i32),
            "Could not access menu bitmap pixels.",
        ));
    }
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u32>(), pixels.len()) };
    let item = MENUITEMINFOW {
        cbSize: mem::size_of::<MENUITEMINFOW>() as u32,
        fMask: MIIM_BITMAP,
        hbmpItem: bitmap,
        ..Default::default()
    };
    unsafe { SetMenuItemInfoW(menu, id, false, &item) }
}

fn delete_menu_bitmaps(bitmaps: Vec<HBITMAP>) -> windows::core::Result<()> {
    let failures = bitmaps
        .into_iter()
        .filter(|bitmap| !unsafe { DeleteObject((*bitmap).into()) }.as_bool())
        .count();
    if failures > 0 {
        return Err(windows::core::Error::new(
            HRESULT(0x80004005u32 as i32),
            format!("Could not release {failures} menu bitmap(s)."),
        ));
    }
    Ok(())
}

fn append_menu_item(
    menu: HMENU,
    id: u32,
    label: &str,
    checked: bool,
    icon: MenuIcon,
    dpi: u32,
    bitmaps: &mut Vec<HBITMAP>,
) -> windows::core::Result<()> {
    let label = wide(label);
    let flags = if checked {
        MF_STRING | MF_CHECKED
    } else {
        MF_STRING
    };
    unsafe { AppendMenuW(menu, flags, id as usize, PCWSTR(label.as_ptr())) }?;
    add_menu_icon(menu, id, icon, dpi, bitmaps)
}

fn populate_menu(
    menu: HMENU,
    language: Language,
    locked: bool,
    dpi: u32,
    bitmaps: &mut Vec<HBITMAP>,
) -> windows::core::Result<()> {
    for (index, label) in language.palette_names().iter().enumerate() {
        append_menu_item(
            menu,
            COLOR_MENU_FIRST_ID + index as u32,
            label,
            false,
            MenuIcon::Swatch(NAMED_COLORS[index].1),
            dpi,
            bitmaps,
        )?;
    }
    append_menu_item(
        menu,
        CUSTOM_COLOR_MENU_ID,
        language.custom_color_label(),
        false,
        MenuIcon::Palette,
        dpi,
        bitmaps,
    )?;
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }?;
    append_menu_item(
        menu,
        EXPORT_MENU_ID,
        language.export_shortcut_label(),
        false,
        MenuIcon::Export,
        dpi,
        bitmaps,
    )?;
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }?;
    append_menu_item(
        menu,
        LOCK_MENU_ID,
        language.lock_label(locked),
        locked,
        MenuIcon::Lock(locked),
        dpi,
        bitmaps,
    )?;
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }?;
    append_menu_item(
        menu,
        ABOUT_MENU_ID,
        language.about_label(),
        false,
        MenuIcon::About,
        dpi,
        bitmaps,
    )?;
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }?;
    append_menu_item(
        menu,
        CLOSE_MENU_ID,
        language.close_label(),
        false,
        MenuIcon::Close,
        dpi,
        bitmaps,
    )
}

fn show_context_menu(
    window: HWND,
    language: Language,
    locked: bool,
    x: i32,
    y: i32,
) -> windows::core::Result<Option<MenuCommand>> {
    let menu = unsafe { CreatePopupMenu() }?;
    let mut bitmaps = Vec::new();
    let result: windows::core::Result<Option<MenuCommand>> = unsafe {
        (|| {
            populate_menu(
                menu,
                language,
                locked,
                GetDpiForWindow(window).max(96),
                &mut bitmaps,
            )?;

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
    let bitmap_result = delete_menu_bitmaps(bitmaps);
    match (result, destroy_result, bitmap_result) {
        (Ok(command), Ok(()), Ok(())) => Ok(command),
        (result, destroy, bitmaps) => {
            let errors = [result.err(), destroy.err(), bitmaps.err()]
                .into_iter()
                .flatten()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            Err(windows::core::Error::new(
                HRESULT(0x80004005u32 as i32),
                errors,
            ))
        }
    }
}

unsafe extern "system" fn about_callback(
    window: HWND,
    notification: TASKDIALOG_NOTIFICATIONS,
    _wparam: WPARAM,
    _lparam: LPARAM,
    context: isize,
) -> HRESULT {
    if notification == TDN_HYPERLINK_CLICKED {
        let language = if context == 1 {
            Language::French
        } else {
            Language::English
        };
        let url = wide(REPOSITORY_URL);
        let result = unsafe {
            ShellExecuteW(
                Some(window),
                w!("open"),
                PCWSTR(url.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        let code = result.0 as isize;
        if code <= 32 {
            let message = format!("{} ({code})", language.about_link_error());
            let text = wide(&message);
            if unsafe {
                MessageBoxW(
                    Some(window),
                    PCWSTR(text.as_ptr()),
                    w!("Privacy Shield"),
                    MB_OK | MB_ICONERROR,
                )
            }
            .0 == 0
            {
                eprintln!("{message}");
            }
        }
    }
    HRESULT(0)
}

fn show_about(window: HWND, language: Language) -> windows::core::Result<()> {
    let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }?;
    // Win32 encodes resource ID 1 as a pointer-sized integer, not a string pointer.
    let icon = unsafe {
        LoadIconW(
            Some(instance.into()),
            PCWSTR(std::ptr::without_provenance(1)),
        )
    }?;
    let title = wide(language.about_label());
    let content = wide(&language.about_content(env!("PRIVACY_SHIELD_VERSION"), REPOSITORY_URL));
    let config = TASKDIALOGCONFIG {
        cbSize: mem::size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: window,
        hInstance: instance.into(),
        dwFlags: TDF_ENABLE_HYPERLINKS | TDF_USE_HICON_MAIN,
        dwCommonButtons: TDCBF_OK_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        Anonymous1: TASKDIALOGCONFIG_0 { hMainIcon: icon },
        pszMainInstruction: w!("Privacy Shield"),
        pszContent: PCWSTR(content.as_ptr()),
        pfCallback: Some(about_callback),
        lpCallbackData: if language == Language::French { 1 } else { 0 },
        ..Default::default()
    };
    unsafe { TaskDialogIndirect(&config, None, None, None) }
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

fn create_panel_window(
    instance: HINSTANCE,
    class_name: PCWSTR,
    config: ShieldConfig,
    width: i32,
    height: i32,
    state: &mut Option<Box<PanelState>>,
) -> windows::core::Result<HWND> {
    // WM_CREATE takes ownership synchronously; otherwise the caller retains it.
    unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name,
            w!("Privacy Shield"),
            WS_POPUP,
            config.x,
            config.y,
            width,
            height,
            None,
            None,
            Some(instance),
            Some((state as *mut Option<Box<PanelState>>).cast()),
        )
    }
}

fn pump_messages(
    mut next: impl FnMut(&mut MSG) -> BOOL,
    mut dispatch: impl FnMut(&MSG),
) -> windows::core::Result<()> {
    let mut message = MSG::default();
    loop {
        match next(&mut message).0 {
            -1 => return Err(windows::core::Error::from_thread()),
            0 => return Ok(()),
            _ => dispatch(&message),
        }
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

    let mut state = Some(Box::new(PanelState {
        config,
        move_cursor,
        language,
        custom_colors: [COLORREF(0); 16],
        pressed_button: None,
        fade: ControlFade::new(Instant::now()),
        locked: false,
    }));
    let window = create_panel_window(
        instance.into(),
        class_name,
        config,
        initial_width,
        initial_height,
        &mut state,
    );
    let window = match window {
        Ok(window) => window,
        Err(error) => {
            report_error(&format!("{} ({error})", language.window_creation_error()));
            return std::process::ExitCode::FAILURE;
        }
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

    let result = pump_messages(
        |message| unsafe { GetMessageW(message, None, 0, 0) },
        |message| unsafe {
            let _ = TranslateMessage(message);
            DispatchMessageW(message);
        },
    );
    if let Err(error) = result {
        let cleanup = unsafe { DestroyWindow(window) }.err();
        let mut message = format!("{} ({error})", language.message_loop_error());
        if let Some(cleanup) = cleanup {
            message.push_str(&format!("; {} ({cleanup})", language.close_error()));
        }
        report_error(&message);
        return std::process::ExitCode::FAILURE;
    }

    std::process::ExitCode::SUCCESS
}

// These handlers require window_proc's PanelState in GWLP_USERDATA, if present.
unsafe fn paint_panel(window: HWND) -> LRESULT {
    unsafe {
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
                    (*state).fade.level(Instant::now()),
                );
            }
        }
        let _ = EndPaint(window, &paint);
        LRESULT(0)
    }
}

unsafe fn panel_nonclient_hit_test(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let mut rect = RECT::default();
        if GetWindowRect(window, &mut rect).is_ok() {
            let (x, y) = screen_coordinates(lparam);
            let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
            let locked = !state.is_null() && (*state).locked;
            if let Some(hit) = panel_hit_test(rect, x, y, GetDpiForWindow(window).max(96), locked) {
                return LRESULT(hit as isize);
            }
        }
        DefWindowProcW(window, message, wparam, lparam)
    }
}

unsafe fn set_panel_cursor(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if !state.is_null() {
            let _ = SetCursor(Some((*state).move_cursor));
            LRESULT(1)
        } else {
            DefWindowProcW(window, message, wparam, lparam)
        }
    }
}

unsafe fn update_panel_hover(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if !state.is_null() {
            let nonclient = match message {
                WM_MOUSEMOVE => Some(false),
                WM_NCMOUSEMOVE => Some(true),
                _ => None,
            };
            if let Err(error) = update_control_hover(window, &mut *state, nonclient) {
                let message = disable_control_fade(window, &mut *state, error);
                report_error(&message);
            }
        }
        DefWindowProcW(window, message, wparam, lparam)
    }
}

unsafe fn handle_fade_timer(window: HWND) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if !state.is_null()
            && let Err(error) = tick_control_fade(window, &mut *state)
        {
            let message = disable_control_fade(window, &mut *state, error);
            report_error(&message);
        }
        LRESULT(0)
    }
}

unsafe fn press_panel_button(window: HWND, lparam: LPARAM) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        let mut rect = RECT::default();
        if !state.is_null() && GetClientRect(window, &mut rect).is_ok() {
            let (x, y) = screen_coordinates(lparam);
            (*state).pressed_button = button_at(rect.right, x, y, GetDpiForWindow(window).max(96));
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
}

unsafe fn release_panel_button(window: HWND, lparam: LPARAM) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if state.is_null() {
            return LRESULT(0);
        }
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
        if pressed != released {
            return LRESULT(0);
        }
        match pressed {
            Some(PanelButton::Menu) => {
                if PostMessageW(Some(window), WM_OPEN_PANEL_MENU, WPARAM(0), LPARAM(0)).is_err() {
                    report_error(language.menu_error());
                }
            }
            Some(PanelButton::Close) => {
                PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0))
                    .unwrap_or_else(|_| report_error(language.close_error()));
            }
            None => {}
        }
        LRESULT(0)
    }
}

unsafe fn open_panel_menu(window: HWND) -> LRESULT {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if state.is_null() {
            return LRESULT(0);
        }

        let language = (*state).language;
        let mut rect = RECT::default();
        if GetClientRect(window, &mut rect).is_err() {
            report_error(language.menu_error());
            return LRESULT(0);
        }
        let (menu, _) = button_rects(rect.right, GetDpiForWindow(window).max(96));
        let mut point = POINT {
            x: menu.left,
            y: menu.bottom,
        };
        if !ClientToScreen(window, &mut point).as_bool() {
            report_error(language.menu_error());
            return LRESULT(0);
        }
        let menu_result = show_context_menu(window, language, (*state).locked, point.x, point.y);
        // Modal APIs dispatch messages, so the window and its state may be gone.
        if !handle_menu_result(window, language, menu_result) {
            return LRESULT(0);
        }
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if !state.is_null()
            && let Err(error) = update_control_hover(window, &mut *state, None)
        {
            let message = disable_control_fade(window, &mut *state, error);
            report_error(&message);
        }
        LRESULT(0)
    }
}

unsafe fn handle_menu_result(
    window: HWND,
    language: Language,
    menu_result: windows::core::Result<Option<MenuCommand>>,
) -> bool {
    unsafe {
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if state.is_null() {
            return false;
        }
        match menu_result {
            Ok(Some(MenuCommand::Color(color))) => {
                repaint_panel(window, color, language);
            }
            Ok(Some(MenuCommand::CustomColor)) => {
                if !select_custom_panel_color(window, state, language) {
                    return false;
                }
            }
            Ok(Some(MenuCommand::ExportShortcut)) => {
                export_panel_shortcut(window, language, (*state).config.color);
            }
            Ok(Some(MenuCommand::ToggleLock)) => {
                (*state).locked = !(*state).locked;
            }
            Ok(Some(MenuCommand::About)) => {
                if let Err(error) = show_about(window, language) {
                    report_error(&format!("{} ({error})", language.about_error()));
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
        true
    }
}

unsafe fn select_custom_panel_color(
    window: HWND,
    state: *mut PanelState,
    language: Language,
) -> bool {
    unsafe {
        let mut custom_colors = (*state).custom_colors;
        let current_color = (*state).config.color;
        let result = custom_color_dialog(window, current_color, &mut custom_colors);
        // The modal dialog may destroy the window and release its state.
        let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
        if state.is_null() {
            return false;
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
        true
    }
}

fn export_panel_shortcut(window: HWND, language: Language, color: Color) {
    unsafe {
        let mut bounds = RECT::default();
        match GetWindowRect(window, &mut bounds) {
            Ok(()) => {
                if let Err(error) = shortcut::export(window, language, bounds, color) {
                    report_error(&format!("{} ({error})", language.shortcut_error()));
                }
            }
            Err(error) => report_error(&format!("{} ({error})", language.shortcut_error())),
        }
    }
}

unsafe fn set_panel_tracking_limits(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        let info = lparam.0 as *mut MINMAXINFO;
        if !info.is_null() {
            set_minimum_track_size(&mut *info, GetDpiForWindow(window).max(96));
            LRESULT(0)
        } else {
            DefWindowProcW(window, message, wparam, lparam)
        }
    }
}

unsafe fn handle_display_change(window: HWND) -> LRESULT {
    unsafe {
        if let Err(error) = reposition_window_on_visible_monitor(window) {
            let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
            if !state.is_null() {
                report_error(&format!("{} ({error})", (*state).language.repaint_error()));
            }
        }
        LRESULT(0)
    }
}

unsafe fn handle_dpi_change(window: HWND, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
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
                let state = &mut *(create.lpCreateParams as *mut Option<Box<PanelState>>);
                let Some(state) = state.take() else {
                    return LRESULT(-1);
                };
                let state = Box::into_raw(state);
                SetLastError(WIN32_ERROR(0));
                let previous = SetWindowLongPtrW(window, GWLP_USERDATA, state as isize);
                if previous == 0 && GetLastError().0 != 0 {
                    drop(Box::from_raw(state));
                    return LRESULT(-1);
                }
                LRESULT(0)
            }
            WM_PAINT => paint_panel(window),
            WM_NCHITTEST => panel_nonclient_hit_test(window, message, wparam, lparam),
            WM_SETCURSOR if uses_move_cursor(lparam) => {
                set_panel_cursor(window, message, wparam, lparam)
            }
            WM_MOUSEMOVE | WM_NCMOUSEMOVE | WM_MOUSELEAVE | WM_NCMOUSELEAVE | WM_EXITSIZEMOVE => {
                update_panel_hover(window, message, wparam, lparam)
            }
            WM_TIMER if wparam.0 == FADE_TIMER_ID => handle_fade_timer(window),
            WM_LBUTTONDOWN => press_panel_button(window, lparam),
            WM_CAPTURECHANGED => {
                let state = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut PanelState;
                if !state.is_null() {
                    (*state).pressed_button = None;
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => release_panel_button(window, lparam),
            WM_CONTEXTMENU => LRESULT(0),
            WM_OPEN_PANEL_MENU => open_panel_menu(window),
            WM_GETMINMAXINFO => set_panel_tracking_limits(window, message, wparam, lparam),
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE => handle_display_change(window),
            WM_DPICHANGED => handle_dpi_change(window, wparam, lparam),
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
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::{
        Win32::{
            Graphics::Gdi::{DIBSECTION, GetObjectW},
            System::LibraryLoader::GetProcAddress,
            UI::{
                Shell::DLLVERSIONINFO,
                WindowsAndMessaging::{
                    EndMenu, GetMenuItemCount, GetMenuItemID, GetMenuItemInfoW, GetMenuState,
                    GetMenuStringW, MENUITEMINFOW, MF_BYCOMMAND, MF_BYPOSITION, MIIM_BITMAP,
                    PM_REMOVE, PeekMessageW, WM_NCRBUTTONUP, WM_RBUTTONUP,
                },
            },
        },
        core::s,
    };

    static MENU_TIMEOUT: AtomicBool = AtomicBool::new(false);
    static FAILED_CREATION_CLEANED_UP: AtomicBool = AtomicBool::new(false);

    struct TestPanel(HWND);

    impl TestPanel {
        fn new() -> Self {
            static REGISTER: std::sync::Once = std::sync::Once::new();
            let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }.unwrap();
            let class_name = w!("PrivacyShield.MessageHandlerTests");
            REGISTER.call_once(|| {
                let class = WNDCLASSW {
                    lpfnWndProc: Some(window_proc),
                    hInstance: instance.into(),
                    lpszClassName: class_name,
                    ..Default::default()
                };
                assert_ne!(unsafe { RegisterClassW(&class) }, 0);
            });
            let config = ShieldConfig::default();
            let mut state = Some(Box::new(PanelState {
                config,
                move_cursor: move_cursor().unwrap(),
                language: Language::English,
                custom_colors: [COLORREF(0); 16],
                pressed_button: None,
                fade: ControlFade::new(Instant::now()),
                locked: false,
            }));
            let window =
                create_panel_window(instance.into(), class_name, config, 300, 200, &mut state)
                    .unwrap();
            assert!(state.is_none());
            Self(window)
        }

        fn state(&self) -> &PanelState {
            let state = unsafe { GetWindowLongPtrW(self.0, GWLP_USERDATA) } as *const PanelState;
            assert!(!state.is_null());
            // The test window owns this state until it is destroyed.
            unsafe { &*state }
        }

        fn state_mut(&mut self) -> &mut PanelState {
            let state = unsafe { GetWindowLongPtrW(self.0, GWLP_USERDATA) } as *mut PanelState;
            assert!(!state.is_null());
            unsafe { &mut *state }
        }

        fn message(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
            unsafe { window_proc(self.0, message, wparam, lparam) }
        }
    }

    impl Drop for TestPanel {
        fn drop(&mut self) {
            unsafe { DestroyWindow(self.0) }.unwrap();
        }
    }

    fn mouse_position(x: i32, y: i32) -> LPARAM {
        LPARAM(((x as u16 as u32) | ((y as u16 as u32) << 16)) as isize)
    }

    #[test]
    fn window_message_hit_testing_respects_the_lock() {
        let mut panel = TestPanel::new();
        let mut rect = RECT::default();
        unsafe { GetWindowRect(panel.0, &mut rect) }.unwrap();
        let point = mouse_position(rect.left + 100, rect.top + 100);
        assert_eq!(
            panel.message(WM_NCHITTEST, WPARAM(0), point).0,
            HTCAPTION as isize
        );
        panel.state_mut().locked = true;
        assert_eq!(
            panel.message(WM_NCHITTEST, WPARAM(0), point).0,
            HTCLIENT as isize
        );
    }

    #[test]
    fn caption_cursor_message_uses_the_move_cursor() {
        let panel = TestPanel::new();
        assert_eq!(
            panel
                .message(WM_SETCURSOR, WPARAM(0), LPARAM(HTCAPTION as isize))
                .0,
            1
        );
    }

    #[test]
    fn mouse_leave_starts_fade_out_for_an_unhovered_panel() {
        let mut panel = TestPanel::new();
        panel.state_mut().fade.from = 100;
        panel.state_mut().fade.target = 100;
        panel.message(WM_MOUSELEAVE, WPARAM(0), LPARAM(0));
        assert_eq!(panel.state().fade.target, 0);
        assert!(panel.state().fade.timer_active);
        unsafe { KillTimer(Some(panel.0), FADE_TIMER_ID) }.unwrap();
    }

    #[test]
    fn menu_lock_command_toggles_the_panel_state() {
        let panel = TestPanel::new();
        for expected in [true, false] {
            assert!(unsafe {
                handle_menu_result(
                    panel.0,
                    Language::English,
                    Ok(Some(MenuCommand::ToggleLock)),
                )
            });
            assert_eq!(panel.state().locked, expected);
        }
        assert!(unsafe { handle_menu_result(panel.0, Language::English, Ok(None)) });
        assert!(!panel.state().locked);
    }

    #[test]
    fn menu_result_is_ignored_when_the_panel_was_destroyed() {
        let panel = TestPanel::new();
        let window = panel.0;
        drop(panel);
        assert!(!unsafe {
            handle_menu_result(window, Language::English, Ok(Some(MenuCommand::ToggleLock)))
        });
    }

    #[test]
    fn mouse_release_only_posts_close_for_a_matching_pressed_button() {
        let mut panel = TestPanel::new();
        let dpi = unsafe { GetDpiForWindow(panel.0) }.max(96);
        let (menu, close) = button_rects(300, dpi);
        let menu_point = mouse_position(menu.left + 1, menu.top + 1);
        let close_point = mouse_position(close.left + 1, close.top + 1);
        panel.state_mut().pressed_button = Some(PanelButton::Close);
        panel.message(WM_LBUTTONUP, WPARAM(0), menu_point);
        let mut message = MSG::default();
        assert!(
            !unsafe { PeekMessageW(&mut message, Some(panel.0), WM_CLOSE, WM_CLOSE, PM_REMOVE) }
                .as_bool()
        );
        assert_eq!(panel.state().pressed_button, None);

        panel.state_mut().pressed_button = Some(PanelButton::Close);
        panel.message(WM_LBUTTONUP, WPARAM(0), close_point);
        assert!(
            unsafe { PeekMessageW(&mut message, Some(panel.0), WM_CLOSE, WM_CLOSE, PM_REMOVE) }
                .as_bool()
        );
    }

    #[test]
    fn capture_change_cancels_the_pressed_button() {
        let mut panel = TestPanel::new();
        panel.state_mut().pressed_button = Some(PanelButton::Menu);
        panel.message(WM_CAPTURECHANGED, WPARAM(0), LPARAM(0));
        assert_eq!(panel.state().pressed_button, None);
    }

    #[test]
    fn pressing_menu_button_captures_mouse_until_release() {
        let panel = TestPanel::new();
        let dpi = unsafe { GetDpiForWindow(panel.0) }.max(96);
        let (menu, _) = button_rects(300, dpi);
        let point = mouse_position(menu.left + 1, menu.top + 1);
        panel.message(WM_LBUTTONDOWN, WPARAM(0), point);
        assert_eq!(panel.state().pressed_button, Some(PanelButton::Menu));
        assert_eq!(unsafe { GetCapture() }, panel.0);
        panel.message(WM_LBUTTONUP, WPARAM(0), point);
        assert_ne!(unsafe { GetCapture() }, panel.0);
        assert_eq!(panel.state().pressed_button, None);
        let mut message = MSG::default();
        assert!(
            unsafe {
                PeekMessageW(
                    &mut message,
                    Some(panel.0),
                    WM_OPEN_PANEL_MENU,
                    WM_OPEN_PANEL_MENU,
                    PM_REMOVE,
                )
            }
            .as_bool()
        );
    }

    #[test]
    fn color_menu_command_updates_the_panel_color() {
        let panel = TestPanel::new();
        let color = Color {
            red: 12,
            green: 34,
            blue: 56,
        };
        assert!(unsafe {
            handle_menu_result(
                panel.0,
                Language::English,
                Ok(Some(MenuCommand::Color(color))),
            )
        });
        assert_eq!(panel.state().config.color, color);
    }

    #[test]
    fn display_change_repositions_an_offscreen_panel() {
        let panel = TestPanel::new();
        unsafe {
            SetWindowPos(
                panel.0,
                None,
                -30000,
                -30000,
                300,
                200,
                SWP_NOACTIVATE | SWP_NOZORDER,
            )
        }
        .unwrap();
        panel.message(WM_DISPLAYCHANGE, WPARAM(0), LPARAM(0));
        let mut rect = RECT::default();
        unsafe { GetWindowRect(panel.0, &mut rect) }.unwrap();
        let monitor = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        assert!(unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool());
        assert!(rect.left >= info.rcWork.left);
        assert!(rect.top >= info.rcWork.top);
        assert!(rect.right <= info.rcWork.right);
        assert!(rect.bottom <= info.rcWork.bottom);
    }

    #[test]
    fn window_messages_apply_minimum_tracking_and_dpi_sizes() {
        let panel = TestPanel::new();
        let mut info = MINMAXINFO::default();
        panel.message(
            WM_GETMINMAXINFO,
            WPARAM(0),
            LPARAM((&mut info as *mut MINMAXINFO) as isize),
        );
        let dpi = unsafe { GetDpiForWindow(panel.0) }.max(96);
        let (width, height) = minimum_size(dpi);
        assert_eq!(
            (info.ptMinTrackSize.x, info.ptMinTrackSize.y),
            (width, height)
        );

        let suggested = RECT {
            left: 20,
            top: 20,
            right: 21,
            bottom: 21,
        };
        panel.message(
            WM_DPICHANGED,
            WPARAM(96),
            LPARAM((&suggested as *const RECT) as isize),
        );
        let mut actual = RECT::default();
        unsafe { GetWindowRect(panel.0, &mut actual) }.unwrap();
        let (width, height) = minimum_size(96);
        assert_eq!((actual.left, actual.top), (20, 20));
        assert_eq!(
            (actual.right - actual.left, actual.bottom - actual.top),
            (width, height)
        );
    }

    #[test]
    fn fade_timer_message_stops_the_timer_at_the_target() {
        let mut panel = TestPanel::new();
        assert_ne!(
            unsafe { SetTimer(Some(panel.0), FADE_TIMER_ID, FADE_INTERVAL_MS, None) },
            0
        );
        let fade = &mut panel.state_mut().fade;
        fade.start = Instant::now() - FADE_DURATION;
        fade.from = 0;
        fade.target = 100;
        fade.timer_active = true;
        panel.message(WM_TIMER, WPARAM(FADE_TIMER_ID), LPARAM(0));
        assert!(!panel.state().fade.timer_active);
        assert_eq!(panel.state().fade.level(Instant::now()), 100);
    }

    unsafe extern "system" fn reject_created_window(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let had_state =
            message == WM_NCDESTROY && unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } != 0;
        let result = unsafe { window_proc(window, message, wparam, lparam) };
        if message == WM_NCDESTROY {
            FAILED_CREATION_CLEANED_UP.store(
                had_state && unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } == 0,
                Ordering::SeqCst,
            );
        }
        if message == WM_CREATE && result.0 == 0 {
            LRESULT(-1)
        } else {
            result
        }
    }

    #[test]
    fn message_loop_reports_errors_without_dispatching() {
        let mut dispatched = false;
        let error = pump_messages(
            |_| {
                unsafe { SetLastError(WIN32_ERROR(1234)) };
                BOOL(-1)
            },
            |_| dispatched = true,
        )
        .unwrap_err();
        assert_eq!(error.code(), HRESULT::from_win32(1234));
        assert!(!dispatched);
    }

    #[test]
    fn message_loop_dispatches_messages_until_quit() {
        let mut results = [BOOL(1), BOOL(0)].into_iter();
        let mut dispatched = 0;
        pump_messages(|_| results.next().unwrap(), |_| dispatched += 1).unwrap();
        assert_eq!(dispatched, 1);
    }

    #[test]
    fn failed_window_creation_keeps_state_owned_by_caller() {
        let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }.unwrap();
        let config = ShieldConfig::default();
        let mut state = Some(Box::new(PanelState {
            config,
            move_cursor: move_cursor().unwrap(),
            language: Language::English,
            custom_colors: [COLORREF(0); 16],
            pressed_button: None,
            fade: ControlFade::new(Instant::now()),
            locked: false,
        }));
        let result = create_panel_window(
            instance.into(),
            w!("PrivacyShield.UnregisteredClass"),
            config,
            300,
            200,
            &mut state,
        );
        assert!(result.is_err());
        assert!(state.is_some());
    }

    #[test]
    fn failed_window_creation_after_transfer_releases_window_state() {
        let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }.unwrap();
        let class_name = w!("PrivacyShield.FailedCreationTest");
        let class = WNDCLASSW {
            lpfnWndProc: Some(reject_created_window),
            hInstance: instance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        assert_ne!(unsafe { RegisterClassW(&class) }, 0);
        FAILED_CREATION_CLEANED_UP.store(false, Ordering::SeqCst);
        let config = ShieldConfig::default();
        let mut state = Some(Box::new(PanelState {
            config,
            move_cursor: move_cursor().unwrap(),
            language: Language::English,
            custom_colors: [COLORREF(0); 16],
            pressed_button: None,
            fade: ControlFade::new(Instant::now()),
            locked: false,
        }));
        let result = create_panel_window(instance.into(), class_name, config, 300, 200, &mut state);
        assert!(result.is_err());
        assert!(state.is_none());
        assert!(FAILED_CREATION_CLEANED_UP.load(Ordering::SeqCst));
    }

    #[test]
    fn task_dialog_common_controls_are_activated() -> windows::core::Result<()> {
        let module = unsafe { GetModuleHandleW(w!("comctl32.dll")) }?;
        let address = unsafe { GetProcAddress(module, s!("DllGetVersion")) }
            .expect("common controls must export DllGetVersion");
        let dll_get_version: unsafe extern "system" fn(*mut DLLVERSIONINFO) -> HRESULT =
            unsafe { mem::transmute(address) };
        let mut info = DLLVERSIONINFO {
            cbSize: mem::size_of::<DLLVERSIONINFO>() as u32,
            ..Default::default()
        };
        unsafe { dll_get_version(&mut info) }.ok()?;
        assert!(info.dwMajorVersion >= 6, "common controls v6 is required");
        Ok(())
    }

    unsafe extern "system" fn cancel_unexpected_menu(
        _window: HWND,
        _message: u32,
        _timer: usize,
        _time: u32,
    ) {
        MENU_TIMEOUT.store(true, Ordering::SeqCst);
        let _ = unsafe { EndMenu() };
    }

    #[test]
    fn menu_button_posts_open_request_and_context_menu_is_ignored() {
        unsafe {
            let instance = GetModuleHandleW(PCWSTR::null()).unwrap();
            let class_name = w!("PrivacyShield.MenuRoutingTest");
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&class), 0);

            let mut state = Some(Box::new(PanelState {
                config: ShieldConfig::default(),
                move_cursor: move_cursor().unwrap(),
                language: Language::English,
                custom_colors: [COLORREF(0); 16],
                pressed_button: Some(PanelButton::Menu),
                fade: ControlFade::new(Instant::now()),
                locked: false,
            }));
            let window = create_panel_window(
                instance.into(),
                class_name,
                ShieldConfig::default(),
                300,
                200,
                &mut state,
            )
            .unwrap();
            assert!(state.is_none(), "window must own state after creation");

            let (button, _) = button_rects(300, GetDpiForWindow(window).max(96));
            let point =
                ((button.left + 1) as u16 as u32) | (((button.top + 1) as u16 as u32) << 16);
            window_proc(window, WM_LBUTTONUP, WPARAM(0), LPARAM(point as isize));
            let mut message = MSG::default();
            assert!(
                PeekMessageW(
                    &mut message,
                    Some(window),
                    WM_OPEN_PANEL_MENU,
                    WM_OPEN_PANEL_MENU,
                    PM_REMOVE,
                )
                .as_bool()
            );
            assert!(
                !PeekMessageW(
                    &mut message,
                    Some(window),
                    WM_CONTEXTMENU,
                    WM_CONTEXTMENU,
                    PM_REMOVE,
                )
                .as_bool()
            );

            for (event, wparam) in [
                (WM_CONTEXTMENU, WPARAM(window.0 as usize)),
                (WM_RBUTTONUP, WPARAM(0)),
                (WM_NCRBUTTONUP, WPARAM(HTCAPTION as usize)),
            ] {
                MENU_TIMEOUT.store(false, Ordering::SeqCst);
                let timer = SetTimer(Some(window), 1, 250, Some(cancel_unexpected_menu));
                assert_ne!(timer, 0);
                window_proc(window, event, wparam, LPARAM(0));
                KillTimer(Some(window), timer).unwrap();
                assert!(!MENU_TIMEOUT.load(Ordering::SeqCst), "event {event:#x}");
            }
            DestroyWindow(window).unwrap();
        }
    }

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
        assert_eq!(
            menu_command(EXPORT_MENU_ID),
            Some(MenuCommand::ExportShortcut)
        );
        assert_eq!(menu_command(LOCK_MENU_ID), Some(MenuCommand::ToggleLock));
        assert_eq!(menu_command(ABOUT_MENU_ID), Some(MenuCommand::About));
        assert_eq!(menu_command(CLOSE_MENU_ID), Some(MenuCommand::Close));
        assert_eq!(menu_command(0), None);
    }

    #[test]
    fn menu_groups_commands_and_marks_locked_state() -> windows::core::Result<()> {
        let expected = [
            100,
            101,
            102,
            103,
            104,
            105,
            CUSTOM_COLOR_MENU_ID,
            0,
            EXPORT_MENU_ID,
            0,
            LOCK_MENU_ID,
            0,
            ABOUT_MENU_ID,
            0,
            CLOSE_MENU_ID,
        ];
        for (language, locked, label) in [
            (Language::English, false, "Lock Position and Size"),
            (Language::English, true, "Unlock Position and Size"),
            (
                Language::French,
                false,
                "Verrouiller la position et la taille",
            ),
            (
                Language::French,
                true,
                "Déverrouiller la position et la taille",
            ),
        ] {
            let menu = unsafe { CreatePopupMenu() }?;
            let mut bitmaps = Vec::new();
            populate_menu(menu, language, locked, 96, &mut bitmaps)?;
            assert_eq!(
                unsafe { GetMenuItemCount(Some(menu)) },
                expected.len() as i32
            );
            for (position, id) in expected.into_iter().enumerate() {
                assert_eq!(unsafe { GetMenuItemID(menu, position as i32) }, id);
                if id == 0 {
                    assert_ne!(
                        unsafe { GetMenuState(menu, position as u32, MF_BYPOSITION) }
                            & MF_SEPARATOR.0,
                        0
                    );
                } else {
                    let mut info = MENUITEMINFOW {
                        cbSize: mem::size_of::<MENUITEMINFOW>() as u32,
                        fMask: MIIM_BITMAP,
                        ..Default::default()
                    };
                    unsafe { GetMenuItemInfoW(menu, id, false, &mut info) }?;
                    assert!(
                        !info.hbmpItem.is_invalid(),
                        "missing icon for menu item {id}"
                    );
                    let icon = match id {
                        COLOR_MENU_FIRST_ID..=105 => {
                            MenuIcon::Swatch(NAMED_COLORS[(id - COLOR_MENU_FIRST_ID) as usize].1)
                        }
                        CUSTOM_COLOR_MENU_ID => MenuIcon::Palette,
                        EXPORT_MENU_ID => MenuIcon::Export,
                        LOCK_MENU_ID => MenuIcon::Lock(locked),
                        ABOUT_MENU_ID => MenuIcon::About,
                        CLOSE_MENU_ID => MenuIcon::Close,
                        _ => panic!("unexpected menu item {id}"),
                    };
                    let mut dib = DIBSECTION::default();
                    let bytes = mem::size_of::<DIBSECTION>() as i32;
                    assert_eq!(
                        unsafe {
                            GetObjectW(
                                info.hbmpItem.into(),
                                bytes,
                                Some((&mut dib as *mut DIBSECTION).cast()),
                            )
                        },
                        bytes
                    );
                    assert!(!dib.dsBm.bmBits.is_null());
                    let pixels = unsafe {
                        std::slice::from_raw_parts(dib.dsBm.bmBits.cast::<u32>(), 16 * 16)
                    };
                    let color =
                        color_from_colorref(COLORREF(unsafe { GetSysColor(COLOR_MENUTEXT) }));
                    assert_eq!(pixels, menu_icon_pixels(icon, 96, color), "menu item {id}");
                }
            }
            let lock_state = unsafe { GetMenuState(menu, 10, MF_BYPOSITION) };
            assert_eq!(lock_state & MF_CHECKED.0 != 0, locked);
            let mut text = [0u16; 64];
            let len = unsafe { GetMenuStringW(menu, LOCK_MENU_ID, Some(&mut text), MF_BYCOMMAND) };
            assert_eq!(String::from_utf16_lossy(&text[..len as usize]), label);
            unsafe { DestroyMenu(menu) }?;
            delete_menu_bitmaps(bitmaps)?;
        }
        Ok(())
    }

    #[test]
    fn menu_swatches_preserve_palette_colors_at_multiple_dpis() {
        let foreground = Color {
            red: 12,
            green: 34,
            blue: 56,
        };
        for dpi in [96, 192] {
            let size = scale(16, dpi) as usize;
            for (_, color) in NAMED_COLORS {
                let pixels = menu_icon_pixels(MenuIcon::Swatch(color), dpi, foreground);
                let expected = 0xff00_0000
                    | (u32::from(color.red) << 16)
                    | (u32::from(color.green) << 8)
                    | u32::from(color.blue);
                assert_eq!(pixels.len(), size * size);
                assert_eq!(pixels[0], 0);
                assert_eq!(pixels[(size / 2) * size + size / 2], expected);
            }
            assert_ne!(
                menu_icon_pixels(MenuIcon::Lock(false), dpi, foreground),
                menu_icon_pixels(MenuIcon::Lock(true), dpi, foreground)
            );
        }
    }

    #[test]
    fn menu_bitmap_is_released_when_item_creation_fails() -> windows::core::Result<()> {
        let mut bitmaps = Vec::new();
        assert!(add_menu_icon(HMENU::default(), 1, MenuIcon::Close, 96, &mut bitmaps).is_err());
        assert_eq!(bitmaps.len(), 1);
        delete_menu_bitmaps(bitmaps)?;
        Ok(())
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
    fn geometry_lock_blocks_drag_and_resize_but_keeps_buttons_interactive() {
        let rect = RECT {
            left: 0,
            top: 0,
            right: 300,
            bottom: 200,
        };
        for (x, y) in [
            (0, 0),
            (150, 0),
            (299, 0),
            (0, 100),
            (299, 100),
            (0, 199),
            (150, 199),
            (299, 199),
            (150, 100),
            (210, 15),
            (270, 15),
        ] {
            assert_eq!(panel_hit_test(rect, x, y, 96, true), Some(HTCLIENT));
        }
        assert_eq!(panel_hit_test(rect, 150, 100, 96, false), Some(HTCAPTION));
        assert_eq!(panel_hit_test(rect, 0, 100, 96, false), Some(HTLEFT));
        assert_eq!(panel_hit_test(rect, -1, 100, 96, true), None);
        assert_eq!(button_at(300, 210, 15, 96), Some(PanelButton::Menu));
        assert_eq!(button_at(300, 270, 15, 96), Some(PanelButton::Close));
    }

    #[test]
    fn panel_rect_is_clamped_to_the_visible_work_area() {
        let rect = RECT {
            left: -2000,
            top: 900,
            right: -1700,
            bottom: 1100,
        };
        let work_area = RECT {
            left: -1920,
            top: 0,
            right: 1920,
            bottom: 1080,
        };

        let clamped = clamp_rect_to_visible_work_area(rect, work_area);

        assert_eq!(clamped.left, -1920);
        assert_eq!(clamped.top, 880);
        assert_eq!(clamped.right, -1620);
        assert_eq!(clamped.bottom, 1080);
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
        for (color, dim, bright) in [(black, 51, 165), (white, 204, 89)] {
            let silhouette = color_from_colorref(control_color(color, 0));
            let hovered = color_from_colorref(control_color(color, 100));
            assert_eq!(silhouette.red, dim);
            assert_eq!(hovered.red, bright);
            assert_ne!(silhouette, color);
            assert!(hovered.red.abs_diff(color.red) > silhouette.red.abs_diff(color.red));
        }
    }

    #[test]
    fn control_fade_reverses_without_jumping() {
        let start = Instant::now();
        let mut fade = ControlFade::new(start);
        assert_eq!(fade.level(start), 0);
        assert!(fade.set_hovered(true, start));
        assert_eq!(fade.level(start + Duration::from_millis(100)), 50);
        let reversal = start + Duration::from_millis(100);
        assert!(fade.set_hovered(false, reversal));
        assert_eq!(fade.level(reversal), 50);
        assert_eq!(fade.level(reversal + Duration::from_millis(100)), 25);
        let second_reversal = reversal + Duration::from_millis(100);
        assert!(fade.set_hovered(true, second_reversal));
        assert_eq!(fade.level(second_reversal), 25);
        assert_eq!(fade.level(second_reversal + Duration::from_millis(100)), 62);
        assert_eq!(fade.level(second_reversal + FADE_DURATION), 100);
        assert!(!fade.set_hovered(true, second_reversal + FADE_DURATION));
        let fade_out = second_reversal + FADE_DURATION;
        assert!(fade.set_hovered(false, fade_out));
        assert_eq!(fade.level(fade_out + FADE_DURATION), 0);
    }
}

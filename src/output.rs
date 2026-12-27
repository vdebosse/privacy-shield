use std::io::{self, Write};

use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_INVALID_HANDLE, ERROR_INVALID_PARAMETER, HANDLE,
};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_MODE, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    GetConsoleMode, GetConsoleWindow, GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleMode,
    WriteConsoleW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MessageBoxW,
};
use windows::core::{HRESULT, PCWSTR, w};

fn has_console() -> windows::core::Result<bool> {
    if !unsafe { GetConsoleWindow() }.0.is_null() {
        return Ok(true);
    }
    match unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } {
        Ok(()) => Ok(true),
        Err(error) if error.code() == HRESULT::from_win32(ERROR_ACCESS_DENIED.0) => Ok(true),
        Err(error)
            if error.code() == HRESULT::from_win32(ERROR_INVALID_HANDLE.0)
                || error.code() == HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

fn dialog(text: &str, error: bool) -> windows::core::Result<()> {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let icon = if error {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    let result = unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            w!("Privacy Shield"),
            MB_OK | icon,
        )
    };
    if result.0 == 0 {
        Err(windows::core::Error::from_thread())
    } else {
        Ok(())
    }
}

fn write_console_content(
    handle: HANDLE,
    content: &[u16],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut offset = 0;
    while offset < content.len() {
        let mut written = 0;
        unsafe { WriteConsoleW(handle, &content[offset..], Some(&mut written), None) }?;
        if written == 0 {
            return Err(io::Error::new(io::ErrorKind::WriteZero, "empty console write").into());
        }
        offset += written as usize;
    }
    Ok(())
}

fn write_console_text(
    handle: HANDLE,
    mode: CONSOLE_MODE,
    text: &str,
    ansi: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if ansi {
        unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) }?;
    }
    let content = if ansi {
        format!("\x1b[1m{text}\x1b[0m")
    } else {
        format!("{text}\n")
    };
    let content: Vec<u16> = content.encode_utf16().collect();
    let write_result = write_console_content(handle, &content);
    let restore_result = if ansi {
        unsafe { SetConsoleMode(handle, mode) }
    } else {
        Ok(())
    };
    match (write_result, restore_result) {
        (Err(write), Err(restore)) => {
            Err(format!("{write}; failed to restore console mode: {restore}").into())
        }
        (Err(error), _) => Err(error),
        (_, Err(error)) => Err(error.into()),
        _ => Ok(()),
    }
}

fn console(text: &str, ansi: bool) -> Result<(), Box<dyn std::error::Error>> {
    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }?;
    if handle.is_invalid() {
        return Err(io::Error::new(io::ErrorKind::BrokenPipe, "invalid standard output").into());
    }

    let mut mode = CONSOLE_MODE(0);
    if unsafe { GetConsoleMode(handle, &mut mode) }.is_ok() {
        write_console_text(handle, mode, text, ansi)?;
    } else {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{text}")?;
        stdout.flush()?;
    }
    Ok(())
}

pub fn show(text: &str, error: bool, ansi: bool) -> Result<(), Box<dyn std::error::Error>> {
    match has_console() {
        Ok(true) => {
            if let Err(failure) = console(text, ansi) {
                dialog(&format!("{text}\n\n{failure}"), true)?;
                return Err(failure);
            }
        }
        Ok(false) => dialog(text, error)?,
        Err(failure) => {
            dialog(&format!("{text}\n\n{failure}"), true)?;
            return Err(failure.into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn redirected_console_output_preserves_unicode_and_omits_ansi_sequences() {
        const CHILD: &str = "PRIVACY_SHIELD_REDIRECTED_OUTPUT_TEST";
        const TEXT: &str = "Privacy Shield: café";
        if std::env::var_os(CHILD).is_some() {
            console(TEXT, true).unwrap();
            return;
        }

        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "output::tests::redirected_console_output_preserves_unicode_and_omits_ansi_sequences",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(TEXT), "{stdout:?}");
        assert!(!stdout.contains('\x1b'), "{stdout:?}");
    }

    #[test]
    fn console_write_reports_invalid_handle() {
        let error = write_console_text(HANDLE::default(), CONSOLE_MODE(0), "text", false)
            .expect_err("writing to an invalid console handle must fail");
        assert_eq!(
            error.downcast_ref::<windows::core::Error>().unwrap().code(),
            HRESULT::from_win32(ERROR_INVALID_HANDLE.0)
        );
    }

    #[test]
    fn ansi_console_write_reports_mode_failure() {
        let error = write_console_text(HANDLE::default(), CONSOLE_MODE(0), "text", true)
            .expect_err("enabling ANSI mode on an invalid handle must fail");
        assert_eq!(
            error.downcast_ref::<windows::core::Error>().unwrap().code(),
            HRESULT::from_win32(ERROR_INVALID_HANDLE.0)
        );
    }
}

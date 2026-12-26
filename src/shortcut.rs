use std::{
    ffi::OsString,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize, IPersistFile,
        },
        UI::{
            Controls::Dialogs::{
                CommDlgExtendedError, GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR,
                OFN_NODEREFERENCELINKS, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
            },
            Shell::{IShellLinkW, ShellLink},
        },
    },
    core::{Interface, PCWSTR, PWSTR, w},
};

use crate::{config::Color, locale::Language};

type ExportResult<T> = Result<T, Box<dyn std::error::Error>>;

struct ComApartment;

impl ComApartment {
    fn new() -> windows::core::Result<Self> {
        // Every successful initialization, including S_FALSE, needs a matching uninitialize.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        Ok(Self)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn arguments(bounds: RECT, color: Color) -> String {
    format!(
        "--x {} --y {} --width {} --height {} --color #{:02X}{:02X}{:02X}",
        bounds.left,
        bounds.top,
        i64::from(bounds.right) - i64::from(bounds.left),
        i64::from(bounds.bottom) - i64::from(bounds.top),
        color.red,
        color.green,
        color.blue
    )
}

fn saved_path(filename: &[u16], language: Language) -> ExportResult<PathBuf> {
    let length = filename
        .iter()
        .position(|&unit| unit == 0)
        .ok_or(language.shortcut_path_error())?;
    let path = PathBuf::from(OsString::from_wide(&filename[..length]));
    if !path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
    {
        return Err(language.shortcut_extension_error().into());
    }
    Ok(path)
}

fn choose_path(window: HWND, language: Language) -> ExportResult<Option<PathBuf>> {
    let mut filename = vec![0_u16; 32768];
    let default_name = wide("Privacy Shield.lnk");
    filename[..default_name.len()].copy_from_slice(&default_name);
    let title = wide(language.export_shortcut_label());
    let mut filter = wide(language.shortcut_filter());
    // The common dialog expects label/pattern pairs followed by an extra NUL.
    filter.extend("*.lnk".encode_utf16().chain([0, 0]));
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: window,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: PWSTR(filename.as_mut_ptr()),
        nMaxFile: filename.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: w!("lnk"),
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_NODEREFERENCELINKS
            | OFN_OVERWRITEPROMPT
            | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut dialog) }.as_bool() {
        let error = unsafe { CommDlgExtendedError() }.0;
        return if error == 0 {
            Ok(None)
        } else {
            Err(format!("0x{error:08X}").into())
        };
    }
    saved_path(&filename, language).map(Some)
}

fn write_shortcut(path: &Path, target: &Path, arguments: &str) -> ExportResult<()> {
    let _apartment = ComApartment::new()?;
    let target = wide_path(target);
    let path = wide_path(path);
    let arguments = wide(arguments);
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(PCWSTR(target.as_ptr()))?;
        link.SetArguments(PCWSTR(arguments.as_ptr()))?;
        let persist: IPersistFile = link.cast()?;
        persist.Save(PCWSTR(path.as_ptr()), true)?;
    }
    Ok(())
}

pub fn export(window: HWND, language: Language, bounds: RECT, color: Color) -> ExportResult<()> {
    let _apartment = ComApartment::new()?;
    let Some(path) = choose_path(window, language)? else {
        return Ok(());
    };
    let target = std::env::current_exe()?;
    write_shortcut(&path, &target, &arguments(bounds, color))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Command, ShieldConfig, parse};
    use windows::Win32::System::Com::STGM_READ;

    #[test]
    fn arguments_restore_negative_bounds_and_exact_color() {
        let bounds = RECT {
            left: -1500,
            top: -50,
            right: -1200,
            bottom: 150,
        };
        let color = Color {
            red: 0x12,
            green: 0x34,
            blue: 0xab,
        };
        let args = arguments(bounds, color);
        assert_eq!(
            parse(args.split_whitespace().map(OsString::from)),
            Command::Run {
                config: ShieldConfig {
                    x: -1500,
                    y: -50,
                    width: 300,
                    height: 200,
                    color
                },
                has_errors: false
            }
        );
    }

    #[test]
    fn save_path_errors_follow_application_language() {
        let unterminated: Vec<u16> = "panel.lnk".encode_utf16().collect();
        let invalid_extension = wide("panel.txt");
        for (language, missing_terminator, invalid_extension_message) in [
            (
                Language::English,
                "Could not read the shortcut destination path.",
                "The destination must have a .lnk extension.",
            ),
            (
                Language::French,
                "Impossible de lire le chemin de destination du raccourci.",
                "Le fichier de destination doit avoir l'extension .lnk.",
            ),
        ] {
            assert_eq!(
                saved_path(&unterminated, language).unwrap_err().to_string(),
                missing_terminator
            );
            assert_eq!(
                saved_path(&invalid_extension, language)
                    .unwrap_err()
                    .to_string(),
                invalid_extension_message
            );
            assert_eq!(
                saved_path(&wide("Panel é.LNK"), language).unwrap(),
                PathBuf::from("Panel é.LNK")
            );
        }
    }

    #[test]
    fn shell_link_round_trips_unicode_paths_and_arguments() -> ExportResult<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "privacy-shield-link-test-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir(&directory)?;
        let target = directory.join("Target é space.exe");
        let shortcut = directory.join("Panel é space.lnk");
        let bounds = RECT {
            left: -1500,
            top: -50,
            right: -1200,
            bottom: 150,
        };
        let expected_args = arguments(
            bounds,
            Color {
                red: 0x12,
                green: 0x34,
                blue: 0xab,
            },
        );
        std::fs::write(&target, b"synthetic target")?;
        write_shortcut(&shortcut, &target, &expected_args)?;

        {
            let _apartment = ComApartment::new()?;
            unsafe {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                let persist: IPersistFile = link.cast()?;
                let path = wide_path(&shortcut);
                persist.Load(PCWSTR(path.as_ptr()), STGM_READ)?;
                let mut actual_args = [0_u16; 512];
                link.GetArguments(&mut actual_args)?;
                let len = actual_args
                    .iter()
                    .position(|&c| c == 0)
                    .ok_or("Arguments not terminated")?;
                assert_eq!(String::from_utf16(&actual_args[..len])?, expected_args);
                let mut actual_target = [0_u16; 1024];
                link.GetPath(&mut actual_target, std::ptr::null_mut(), 0)?;
                let len = actual_target
                    .iter()
                    .position(|&c| c == 0)
                    .ok_or("Path not terminated")?;
                assert_eq!(
                    std::fs::canonicalize(PathBuf::from(OsString::from_wide(
                        &actual_target[..len]
                    )))?,
                    std::fs::canonicalize(&target)?
                );
            }
        }

        std::fs::remove_file(&shortcut)?;
        std::fs::remove_file(&target)?;
        std::fs::remove_dir(&directory)?;
        Ok(())
    }

    #[test]
    fn writing_to_a_missing_directory_reports_failure() -> ExportResult<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "privacy-shield-missing-{}-{unique}",
            std::process::id()
        ));
        let path = directory.join("panel.lnk");
        assert!(!directory.exists());
        assert!(write_shortcut(&path, &std::env::current_exe()?, "--x 0").is_err());
        assert!(!path.exists());
        Ok(())
    }
}

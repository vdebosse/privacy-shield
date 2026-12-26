#![cfg(windows)]

use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

use windows::{
    Win32::{
        Foundation::FreeLibrary,
        System::LibraryLoader::{
            FindResourceW, LOAD_LIBRARY_AS_DATAFILE, LoadLibraryExW, LoadResource, LockResource,
            SizeofResource,
        },
    },
    core::PCWSTR,
};

#[link(name = "shell32")]
unsafe extern "system" {
    fn ExtractIconExW(
        file: *const u16,
        index: i32,
        large: *mut *mut std::ffi::c_void,
        small: *mut *mut std::ffi::c_void,
        count: u32,
    ) -> u32;
}

#[test]
fn executable_contains_an_icon() {
    let path: Vec<u16> = std::ffi::OsStr::new(env!("CARGO_BIN_EXE_PrivacyShield"))
        .encode_wide()
        .chain([0])
        .collect();
    let icons = unsafe { ExtractIconExW(path.as_ptr(), -1, null_mut(), null_mut(), 0) };
    assert!(icons > 0 && icons != u32::MAX, "no executable icon found");
}

#[test]
fn executable_manifest_enables_common_controls_v6() -> Result<(), Box<dyn std::error::Error>> {
    let path: Vec<u16> = std::ffi::OsStr::new(env!("CARGO_BIN_EXE_PrivacyShield"))
        .encode_wide()
        .chain([0])
        .collect();
    let module = unsafe { LoadLibraryExW(PCWSTR(path.as_ptr()), None, LOAD_LIBRARY_AS_DATAFILE) }?;
    let resource = unsafe {
        FindResourceW(
            Some(module),
            PCWSTR(std::ptr::without_provenance(1)),
            PCWSTR(std::ptr::without_provenance(24)),
        )
    };
    assert!(!resource.0.is_null(), "missing application manifest");
    let length = unsafe { SizeofResource(Some(module), resource) } as usize;
    assert!(length > 0, "empty application manifest");
    let data = unsafe { LockResource(LoadResource(Some(module), resource)?) };
    assert!(!data.is_null(), "could not read application manifest");
    let manifest = std::str::from_utf8(unsafe { std::slice::from_raw_parts(data.cast(), length) })?;
    assert!(manifest.contains("Microsoft.Windows.Common-Controls"));
    assert!(manifest.contains("6.0.0.0"));
    unsafe { FreeLibrary(module) }?;
    Ok(())
}

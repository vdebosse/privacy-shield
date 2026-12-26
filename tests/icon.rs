#![cfg(windows)]

use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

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

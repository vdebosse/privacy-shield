#![cfg(windows)]

use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

#[link(name = "version")]
unsafe extern "system" {
    fn GetFileVersionInfoSizeW(file: *const u16, handle: *mut u32) -> u32;
    fn GetFileVersionInfoW(file: *const u16, handle: u32, length: u32, data: *mut c_void) -> i32;
    fn VerQueryValueW(
        data: *const c_void,
        sub_block: *const u16,
        value: *mut *mut c_void,
        length: *mut u32,
    ) -> i32;
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain([0]).collect()
}

fn query(data: &[u32], key: &str) -> (*mut c_void, u32) {
    let mut value = null_mut();
    let mut length = 0;
    let result = unsafe {
        VerQueryValueW(
            data.as_ptr().cast(),
            wide(OsStr::new(key)).as_ptr(),
            &mut value,
            &mut length,
        )
    };
    assert_ne!(result, 0, "missing version property: {key}");
    assert!(!value.is_null(), "null version property: {key}");
    (value, length)
}

fn query_string(data: &[u32], key: &str) -> String {
    let (value, length) = query(data, &format!("\\StringFileInfo\\040904b0\\{key}"));
    assert!(length > 0, "empty version property: {key}");
    let chars = unsafe { std::slice::from_raw_parts(value.cast::<u16>(), (length - 1) as usize) };
    String::from_utf16(chars).expect("invalid UTF-16 in version information")
}

#[test]
fn executable_contains_current_version_and_product_details() {
    let file = wide(OsStr::new(env!("CARGO_BIN_EXE_PrivacyShield")));
    let size = unsafe { GetFileVersionInfoSizeW(file.as_ptr(), null_mut()) };
    assert_ne!(size, 0, "executable has no version resource");
    let mut data = vec![0u32; (size as usize).div_ceil(4)];
    let result = unsafe { GetFileVersionInfoW(file.as_ptr(), 0, size, data.as_mut_ptr().cast()) };
    assert_ne!(result, 0, "could not read executable version resource");

    let version = env!("PRIVACY_SHIELD_VERSION");
    for (key, expected) in [
        ("CompanyName", "Vincent DEBOSSE"),
        ("FileDescription", "Privacy Shield"),
        ("FileVersion", version),
        ("LegalCopyright", "Copyright (c) 2026 Vincent DEBOSSE"),
        ("OriginalFilename", "PrivacyShield.exe"),
        ("ProductName", "Privacy Shield"),
        ("ProductVersion", version),
    ] {
        assert_eq!(query_string(&data, key), expected, "{key}");
    }

    let (fixed, length) = query(&data, "\\");
    assert!(length >= 24, "invalid fixed version information");
    let fields = fixed.cast::<u32>();
    let parts: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    let expected_ms = (parts[0] << 16) | parts[1];
    let expected_ls = parts[2] << 16;
    unsafe {
        assert_eq!(fields.add(2).read_unaligned(), expected_ms);
        assert_eq!(fields.add(3).read_unaligned(), expected_ls);
        assert_eq!(fields.add(4).read_unaligned(), expected_ms);
        assert_eq!(fields.add(5).read_unaligned(), expected_ls);
    }
}

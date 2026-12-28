// The test of the version information of a built program, shared by the `windows_version_info.rs` of
// `matsu` and `matsu-script` (`include!`): it reads the resource the way Explorer does and compares it
// with what `version.rc` and the workspace version say. Each of them calls `check_version_info`.

use std::os::windows::ffi::OsStrExt;

use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};
use windows::core::PCWSTR;

fn wide(text: &str) -> Vec<u16> {
    std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// The value at `sub_block` of the version resource `data`: its address and its length (in UTF-16
/// units for a string, in bytes otherwise).
fn query(data: &[u8], sub_block: &str) -> (*const core::ffi::c_void, usize) {
    let sub_block_wide = wide(sub_block);
    let mut value = std::ptr::null_mut();
    let mut len = 0;
    // SAFETY: `data` is what GetFileVersionInfoW filled, the name is NUL-terminated, and the two out
    // pointers are locals. The returned pointer points into `data`.
    let found = unsafe {
        VerQueryValueW(
            data.as_ptr().cast(),
            PCWSTR(sub_block_wide.as_ptr()),
            &raw mut value,
            &raw mut len,
        )
    };
    assert!(found.as_bool() && len > 0, "no {sub_block}");
    (value.cast_const(), len as usize)
}

/// Checks the version information of the program at `exe`, whose file name is `name.exe`.
fn check_version_info(exe: &str, name: &str, description: &str) {
    let path = wide(exe);
    // SAFETY: `path` is NUL-terminated and lives through both calls.
    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(path.as_ptr()), None) };
    assert!(size > 0, "{exe} has no version information");
    let mut data = vec![0u8; size as usize];
    // SAFETY: the buffer has the `size` bytes that are passed.
    unsafe {
        GetFileVersionInfoW(PCWSTR(path.as_ptr()), None, size, data.as_mut_ptr().cast())
            .expect("reading the version information");
    }

    let version = env!("CARGO_PKG_VERSION");
    let original = format!("{name}.exe");
    for (field, expected) in [
        ("CompanyName", "stofu5678"),
        ("FileDescription", description),
        ("FileVersion", version),
        ("InternalName", name),
        ("LegalCopyright", "Copyright (c) 2026 stofu5678. MIT OR Apache-2.0"),
        ("OriginalFilename", original.as_str()),
        ("ProductName", "MATSU Editor"),
        ("ProductVersion", version),
    ] {
        let (value, len) = query(&data, &format!("\\StringFileInfo\\040904B0\\{field}"));
        // SAFETY: a string value is `len` UTF-16 units inside `data`, aligned as the resource format
        // requires.
        let units = unsafe { std::slice::from_raw_parts(value.cast::<u16>(), len) };
        let text = String::from_utf16_lossy(units);
        assert_eq!(text.trim_end_matches('\0'), expected, "{field} of {exe}");
    }

    // The numbers, which Windows and installers compare: major.minor.patch.0.
    let (value, len) = query(&data, "\\");
    assert_eq!(len, size_of::<VS_FIXEDFILEINFO>());
    // SAFETY: the root block is a VS_FIXEDFILEINFO inside `data`; read it without assuming alignment.
    let fixed = unsafe { value.cast::<VS_FIXEDFILEINFO>().read_unaligned() };
    let numbers = |high: u32, low: u32| {
        format!(
            "{}.{}.{}.{}",
            high >> 16,
            high & 0xffff,
            low >> 16,
            low & 0xffff
        )
    };
    let core_version = version.split(['-', '+']).next().unwrap_or_default();
    let expected = format!("{core_version}.0");
    assert_eq!(
        numbers(fixed.dwFileVersionMS, fixed.dwFileVersionLS),
        expected
    );
    assert_eq!(
        numbers(fixed.dwProductVersionMS, fixed.dwProductVersionLS),
        expected
    );
}

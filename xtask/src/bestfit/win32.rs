//! The Windows calls of the best-fit generator: `WideCharToMultiByte` and what goes with it.

#![expect(
    unsafe_code,
    reason = "calls the Windows API through FFI, which needs unsafe"
)]

use std::ptr::{null, null_mut};

use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Globalization::{
    CPINFO, GetCPInfo, IsValidCodePage, MultiByteToWideChar, WideCharToMultiByte,
};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;

/// What `WideCharToMultiByte` wrote for a piece of text.
pub(super) struct Converted {
    pub(super) bytes: [u8; 16],
    pub(super) len: usize,
    /// `lpUsedDefaultChar`: Windows wrote the default character. Always false when the call was
    /// made without asking for it.
    pub(super) used_default: bool,
}

impl Converted {
    pub(super) fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

/// `IsValidCodePage`.
pub(super) fn is_valid_code_page(page: u32) -> bool {
    // SAFETY: the call takes a number and touches no memory of ours.
    unsafe { IsValidCodePage(page) != 0 }
}

/// The default character (`CPINFO.DefaultChar`), the longest character in bytes and the lead
/// byte ranges (`CPINFO.LeadByte`, pairs of first and last byte) of a code page.
pub(super) fn code_page_info(page: u32) -> Option<CodePageInfo> {
    let mut info = CPINFO {
        MaxCharSize: 0,
        DefaultChar: [0; 2],
        LeadByte: [0; 12],
    };
    // SAFETY: `info` is a valid `CPINFO` that lives until the call returns.
    let ok = unsafe { GetCPInfo(page, &mut info) };
    if ok == 0 {
        return None;
    }
    // The ranges end with a pair of zeros.
    let leads = info
        .LeadByte
        .as_chunks::<2>()
        .0
        .iter()
        .take_while(|pair| pair[0] != 0 || pair[1] != 0)
        .map(|pair| (pair[0], pair[1]))
        .collect();
    Some(CodePageInfo {
        default_char: info.DefaultChar,
        max_char_size: info.MaxCharSize,
        leads,
    })
}

/// What `GetCPInfo` says about a code page.
pub(super) struct CodePageInfo {
    pub(super) default_char: [u8; 2],
    pub(super) max_char_size: u32,
    /// The lead byte ranges: first and last byte.
    pub(super) leads: Vec<(u8, u8)>,
}

/// What `MultiByteToWideChar` wrote for a byte sequence.
pub(super) struct Wide {
    units: [u16; 8],
    len: usize,
}

impl Wide {
    pub(super) fn as_slice(&self) -> &[u16] {
        &self.units[..self.len]
    }
}

/// `MultiByteToWideChar(page, flags, bytes, ...)`. The error is the value of `GetLastError`.
pub(super) fn to_wide(page: u32, flags: u32, bytes: &[u8]) -> Result<Wide, u32> {
    let mut units = [0u16; 8];
    // SAFETY: `bytes` and `units` are valid for the lengths that are passed.
    let written = unsafe {
        MultiByteToWideChar(
            page,
            flags,
            bytes.as_ptr(),
            bytes.len() as i32,
            units.as_mut_ptr(),
            units.len() as i32,
        )
    };
    if written <= 0 {
        // SAFETY: reads the thread's last error.
        return Err(unsafe { GetLastError() });
    }
    Ok(Wide {
        units,
        len: written as usize,
    })
}

/// `WideCharToMultiByte(page, flags, units, ...)` with the default default character. With
/// `ask_default` the call passes `lpUsedDefaultChar`; some code pages refuse that, which is an
/// error. The error is the value of `GetLastError`.
pub(super) fn convert(
    page: u32,
    flags: u32,
    units: &[u16],
    ask_default: bool,
) -> Result<Converted, u32> {
    let mut bytes = [0u8; 16];
    let mut used = 0;
    let used_pointer = if ask_default { &mut used } else { null_mut() };
    // SAFETY: `units` and `bytes` are valid for the lengths that are passed, the default
    // character is null (the code page's own), and `used_pointer` is null or points to `used`,
    // which lives until the call returns.
    let written = unsafe {
        WideCharToMultiByte(
            page,
            flags,
            units.as_ptr(),
            units.len() as i32,
            bytes.as_mut_ptr(),
            bytes.len() as i32,
            null(),
            used_pointer,
        )
    };
    if written <= 0 {
        // SAFETY: reads the thread's last error.
        return Err(unsafe { GetLastError() });
    }
    Ok(Converted {
        bytes,
        len: written as usize,
        used_default: used != 0,
    })
}

/// The version of Windows (major, minor, build), from `RtlGetVersion`, which does not lie about
/// the version as `GetVersionEx` does for a program without a manifest.
pub(super) fn windows_version() -> (u32, u32, u32) {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        dwMajorVersion: 0,
        dwMinorVersion: 0,
        dwBuildNumber: 0,
        dwPlatformId: 0,
        szCSDVersion: [0; 128],
    };
    // SAFETY: `info` is a valid `OSVERSIONINFOW` with its size set; it lives until the call
    // returns.
    unsafe { RtlGetVersion(&mut info) };
    (info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber)
}

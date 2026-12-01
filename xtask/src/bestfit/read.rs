//! The reading direction of the measurement: every byte sequence of a code page that Windows
//! reads as a character, and MATSU Editor's table alone reads otherwise or not at all.
//!
//! Sakura reads a code page with `MultiByteToWideChar` and `nToWideCharFlags`, which is 0
//! (`CCodePage::CPToUni`, CCodePage.cpp lines 23 and 82). A sequence counts as a character for
//! Windows when the same call with `MB_ERR_INVALID_CHARS` also succeeds: without the flag, Windows
//! writes a replacement for bytes it does not know, which MATSU Editor keeps as stand-ins instead.
//!
//! The sequences: every byte; for a double-byte code page, every lead byte that `GetCPInfo`
//! names with every trail byte; for GB18030, every four-byte sequence of the form
//! lead, 0x30..=0x39, 0x81..=0xFE, 0x30..=0x39.

use matsu_core::encoding::{CodePageShape, Encoding};

use super::win32;

/// `MB_ERR_INVALID_CHARS`.
const MB_ERR_INVALID_CHARS: u32 = 0x8;
/// `ERROR_INVALID_FLAGS`.
const ERROR_INVALID_FLAGS: u32 = 1004;
/// How many examples of each kind the report lists.
const EXAMPLES: usize = 8;

/// What was measured for the reading direction of one code page.
#[derive(Default)]
pub(crate) struct ReadResult {
    /// The byte sequences that go into the file, sorted by length and bytes, with Windows' text.
    pub(crate) entries: Vec<(Vec<u8>, String)>,
    /// Both read it, as the same text.
    pub(crate) same: u64,
    /// Both read it, as different text (an entry).
    pub(crate) differ: u64,
    /// Windows reads it, MATSU Editor's table does not (an entry).
    pub(crate) matsu_missing: u64,
    /// MATSU Editor's table reads it, Windows does not (no entry: MATSU keeps reading it).
    pub(crate) windows_missing: u64,
    /// Neither reads it.
    pub(crate) both_invalid: u64,
    /// Windows answered its default character (`?` or U+FFFD) for a sequence that it called
    /// valid; counted as not read by Windows.
    pub(crate) default_read: u64,
    /// Windows' text is not a valid scalar sequence (not an entry).
    pub(crate) not_scalar: u64,
    /// Sequences that start with an ASCII byte and differ (not an entry: ASCII is the same in
    /// every code page here).
    pub(crate) ascii_differs: u64,
    pub(crate) examples: Vec<String>,
    /// Why nothing was measured, if so.
    pub(crate) skipped: Option<String>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn codes(text: &str) -> String {
    text.chars()
        .map(|c| format!("{:04X}", c as u32))
        .collect::<Vec<_>>()
        .join("+")
}

/// Calls `visit` with every byte sequence of the shape, in the order of the file: by length, then
/// by the bytes.
fn for_each_sequence(shape: CodePageShape, leads: &[(u8, u8)], mut visit: impl FnMut(&[u8])) {
    for byte in 0..=0xFFu8 {
        visit(&[byte]);
    }
    if shape == CodePageShape::Single {
        return;
    }
    for lead in 0..=0xFFu8 {
        if !leads
            .iter()
            .any(|&(first, last)| (first..=last).contains(&lead))
        {
            continue;
        }
        for trail in 0..=0xFFu8 {
            visit(&[lead, trail]);
        }
    }
    if shape != CodePageShape::Gb {
        return;
    }
    for first in 0x81..=0xFEu8 {
        for second in 0x30..=0x39u8 {
            for third in 0x81..=0xFEu8 {
                for fourth in 0x30..=0x39u8 {
                    visit(&[first, second, third, fourth]);
                }
            }
        }
    }
}

/// Measures the reading direction of `page` (a code page of MATSU Editor that Windows has).
pub(crate) fn measure_read(page: u16, shape: CodePageShape, leads: &[(u8, u8)]) -> ReadResult {
    let mut result = ReadResult::default();
    let number = u32::from(page);
    if let Err(error) = win32::to_wide(number, MB_ERR_INVALID_CHARS, b"A") {
        result.skipped = Some(if error == ERROR_INVALID_FLAGS {
            "MultiByteToWideChar refuses MB_ERR_INVALID_CHARS".into()
        } else {
            format!("MultiByteToWideChar fails (error {error})")
        });
        return result;
    }
    let Some(encoding) = Encoding::from_sakura_code(i32::from(page)) else {
        result.skipped = Some("MATSU Editor has no such code page".into());
        return result;
    };
    let codec = encoding.codec();
    for_each_sequence(shape, leads, |bytes| {
        let windows = match win32::to_wide(number, MB_ERR_INVALID_CHARS, bytes) {
            Ok(_) => win32::to_wide(number, 0, bytes).ok(),
            Err(_) => None,
        };
        let ours = codec.decode_exact(bytes);
        let windows_text = match &windows {
            Some(wide) => {
                match char::decode_utf16(wide.as_slice().iter().copied())
                    .collect::<Result<String, _>>()
                {
                    // Windows answers its default character, or U+0000, for some sequences that
                    // it still calls valid (the unassigned four-byte sequences of GB18030, a lone
                    // lead byte of EUC-KR): not a reading.
                    Ok(text)
                        if (text == "?" && bytes != b"?")
                            || text == "\u{FFFD}"
                            || (text == "\0" && bytes != [0]) =>
                    {
                        result.default_read += 1;
                        None
                    }
                    Ok(text) => Some(text),
                    Err(_) => {
                        result.not_scalar += 1;
                        return;
                    }
                }
            }
            None => None,
        };
        let note = |result: &mut ReadResult, what: &str, windows: &str, ours: &str| {
            if result.examples.len() < 4 * EXAMPLES
                && result
                    .examples
                    .iter()
                    .filter(|example| example.starts_with(what))
                    .count()
                    < EXAMPLES
            {
                result.examples.push(format!(
                    "{what}: {} Windows {windows} MATSU {ours}",
                    hex(bytes)
                ));
            }
        };
        match (windows_text, ours) {
            (Some(windows), Some(ours)) if windows == ours => result.same += 1,
            (Some(windows), ours) => {
                if bytes[0] < 0x80 {
                    result.ascii_differs += 1;
                    return;
                }
                match &ours {
                    Some(ours) => {
                        result.differ += 1;
                        note(&mut result, "differs", &codes(&windows), &codes(ours));
                    }
                    None => {
                        result.matsu_missing += 1;
                        note(&mut result, "only Windows", &codes(&windows), "-");
                    }
                }
                result.entries.push((bytes.to_vec(), windows));
            }
            (None, Some(ours)) => {
                result.windows_missing += 1;
                note(&mut result, "only MATSU", "-", &codes(&ours));
            }
            (None, None) => result.both_invalid += 1,
        }
    });
    result
}

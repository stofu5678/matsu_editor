//! A small reader for the ini file next to the program (`matsu.exe.ini` and its names on the other OSes,
//! `location::ExeIni`), with the rules of the Windows `GetPrivateProfileString` / `GetPrivateProfileInt` that
//! Sakura reads it with (`CControlProcess.cpp`, `GetIniFileName` and `GetPrivateIniFileName`):
//!
//! - section and key names are compared without regard to case (ASCII; the names Sakura asks for are ASCII);
//! - white space around a key and around a value is dropped (`MultiUser = 1` is `MultiUser=1`);
//! - a value in a pair of the same quotes (`"..."` or `'...'`) is the text between them;
//! - a line that starts with `;` is a comment; a line without `=` is nothing;
//! - the first match wins, also across sections of the same name.
//!
//! It is not the parser of `matsu.ini` ([`crate::Profile`], which keeps every line and follows `CProfile`):
//! that file is read by Sakura's own reader and has other rules. The text is UTF-8 (with or without BOM) or
//! UTF-16 with a BOM; anything else is read as Shift_JIS.

/// The lines of one file, as `(section, key, value)`.
#[derive(Debug, Default)]
pub(crate) struct PrivateProfile {
    entries: Vec<(String, String, String)>,
}

impl PrivateProfile {
    pub(crate) fn parse(bytes: &[u8]) -> Self {
        let text = decode(bytes);
        let mut entries = Vec::new();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[') {
                if let Some(end) = rest.find(']') {
                    section = rest[..end].trim().to_owned();
                }
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                entries.push((
                    section.clone(),
                    key.trim().to_owned(),
                    unquote(value.trim()).to_owned(),
                ));
            }
        }
        Self { entries }
    }

    /// The value of `key` in `section`, as `GetPrivateProfileString` gives it.
    pub(crate) fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(s, k, _)| s.eq_ignore_ascii_case(section) && k.eq_ignore_ascii_case(key))
            .map(|(_, _, v)| v.as_str())
    }

    /// The value as `GetPrivateProfileInt` gives it ([`parse_int`]): a missing key or an empty value is
    /// `default`.
    pub(crate) fn get_int(&self, section: &str, key: &str, default: i32) -> i32 {
        self.get(section, key)
            .and_then(parse_int)
            .unwrap_or(default)
    }
}

/// An integer as `GetPrivateProfileInt` reads it, for the integers of the file next to the program only
/// (`matsu.ini` keeps `value::parse_long`).
///
/// Measured on Windows 11 (ARM64), 2026-11-30, with `kernel32!GetPrivateProfileIntW` (default 77): the result is
/// `RtlUnicodeStringToInteger` with base 0, the model of Wine too. White space, an optional sign, then `0x`
/// (hexadecimal), `0o` (octal) or `0b` (binary) with lower-case letters only, or else decimal, up to the first
/// character that is not a digit of that base. `0x1` is 1, `0X1` is 0 (an upper-case X is not a prefix: the
/// decimal "0" stops at it), `-0x2` is -2, `0o7` is 7, `0b10` is 2, `12abc` is 12, `abc` is 0, `+3` is 3, `0x`
/// is 0, `010` is 10 (a leading zero is not octal), `4294967297` is 1 (it wraps at 32 bits), and an empty value
/// is the default (`None` here). The sign negates the 32 bits, so a number is not zero whenever Sakura's is not.
pub(crate) fn parse_int(value: &str) -> Option<i32> {
    let text = value.trim_start();
    if text.is_empty() {
        return None;
    }
    let (negative, text) = match text.as_bytes()[0] {
        b'-' => (true, &text[1..]),
        b'+' => (false, &text[1..]),
        _ => (false, text),
    };
    let (radix, digits) = match text.as_bytes() {
        [b'0', b'x', ..] => (16, &text[2..]),
        [b'0', b'o', ..] => (8, &text[2..]),
        [b'0', b'b', ..] => (2, &text[2..]),
        _ => (10, text),
    };
    let mut number: u32 = 0;
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else {
            break;
        };
        number = number.wrapping_mul(radix).wrapping_add(digit);
    }
    let number = if negative {
        number.wrapping_neg()
    } else {
        number
    };
    Some(number as i32)
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|v| v.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        return String::from_utf8_lossy(rest).into_owned();
    }
    for (bom, encoding) in [
        (&b"\xFF\xFE"[..], encoding_rs::UTF_16LE),
        (&b"\xFE\xFF"[..], encoding_rs::UTF_16BE),
    ] {
        if let Some(rest) = bytes.strip_prefix(bom) {
            return encoding.decode_without_bom_handling(rest).0.into_owned();
        }
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::SHIFT_JIS
            .decode_without_bom_handling(bytes)
            .0
            .into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(text: &str) -> PrivateProfile {
        PrivateProfile::parse(text.as_bytes())
    }

    #[test]
    fn names_are_case_insensitive_and_white_space_is_dropped() {
        let f = p("[settings]\r\n  multiuser = 1 \r\nUSERSUBFOLDER =  mine\r\n");
        assert_eq!(f.get("Settings", "MultiUser"), Some("1"));
        assert_eq!(f.get_int("Settings", "MultiUser", 0), 1);
        assert_eq!(f.get("Settings", "UserSubFolder"), Some("mine"));
        assert_eq!(f.get("Other", "MultiUser"), None);
    }

    #[test]
    fn quotes_comments_and_the_first_match() {
        let f = p(
            "; comment\n[Settings]\nUserSubFolder=\"a b\"\nx='y'\nUserSubFolder=late\n[settings]\nz=1\nnoequals\n",
        );
        assert_eq!(f.get("Settings", "UserSubFolder"), Some("a b"));
        assert_eq!(f.get("Settings", "x"), Some("y"));
        // the same section name later in the file is looked at too
        assert_eq!(f.get("Settings", "z"), Some("1"));
        assert_eq!(f.get("Settings", "noequals"), None);
        // a lone quote stays
        assert_eq!(p("[S]\nk=\"a\n").get("S", "k"), Some("\"a"));
    }

    #[test]
    fn numbers_follow_the_private_profile_rules() {
        let f = p("[S]\na=7x\nb=abc\nc=-1\nd= 3\ne=\n");
        assert_eq!(f.get_int("S", "a", 0), 7);
        // no digits: 0, as `RtlUnicodeStringToInteger` gives (only an empty value is the default)
        assert_eq!(f.get_int("S", "b", 5), 0);
        assert_eq!(f.get_int("S", "c", 0), -1);
        assert_eq!(f.get_int("S", "d", 0), 3);
        assert_eq!(f.get_int("S", "e", 9), 9);
        assert_eq!(f.get_int("S", "none", 4), 4);
    }

    #[test]
    fn integers_are_read_with_base_zero() {
        for (text, want) in [
            ("1", Some(1)),
            (" 1", Some(1)),
            ("0x1", Some(1)),
            // an upper-case X is not a prefix: decimal "0", which stops at the X
            ("0X1", Some(0)),
            ("0O7", Some(0)),
            ("0B10", Some(0)),
            ("0xff", Some(255)),
            ("-0x2", Some(-2)),
            ("+3", Some(3)),
            ("0o7", Some(7)),
            ("0b10", Some(2)),
            ("12abc", Some(12)),
            ("010", Some(10)),
            ("0x", Some(0)),
            ("abc", Some(0)),
            ("-1", Some(-1)),
            ("", None),
            ("   ", None),
            // wraps like 32 bits, and stays a number that is not zero
            ("4294967297", Some(1)),
        ] {
            assert_eq!(parse_int(text), want, "{text:?}");
        }
        let f = p("[Settings]\nMultiUser=0x1\nUserRootFolder=0b10\nUserSubFolder=x\n");
        assert_eq!(f.get_int("Settings", "MultiUser", 0), 1);
        assert_eq!(f.get_int("Settings", "UserRootFolder", 0), 2);
        // an empty value is the default
        assert_eq!(p("[S]\nk=\n").get_int("S", "k", 9), 9);
    }

    #[test]
    fn utf8_bom_utf16_and_shift_jis_are_read() {
        let mut bom = b"\xEF\xBB\xBF".to_vec();
        bom.extend_from_slice(b"[Settings]\nMultiUser=1\n");
        assert_eq!(
            PrivateProfile::parse(&bom).get("Settings", "MultiUser"),
            Some("1")
        );
        let mut utf16 = vec![0xFF, 0xFE];
        for unit in "[Settings]\r\nUserSubFolder=あ\r\n".encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(
            PrivateProfile::parse(&utf16).get("Settings", "UserSubFolder"),
            Some("あ")
        );
        let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode("[Settings]\nUserSubFolder=設定\n");
        assert_eq!(
            PrivateProfile::parse(&sjis).get("Settings", "UserSubFolder"),
            Some("設定")
        );
    }
}

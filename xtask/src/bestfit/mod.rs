//! `cargo xtask bestfit` (Windows only): measures what `WideCharToMultiByte` writes for every
//! character that a code page cannot hold, and writes the best-fit tables of
//! `matsu_core::encoding::bestfit` (`crates/matsu-core/src/encoding/bestfit/<page>.txt`).
//!
//! It also measures where Windows and MATSU Editor's own table of a code page differ although
//! both know the character or the bytes (`matsu_core::encoding::winmap`): the characters that
//! both write, to different bytes (`winmap/write/<page>.txt`), and the byte sequences that
//! Windows reads and MATSU Editor reads as other text or not at all (`winmap/read/<page>.txt`,
//! `read.rs`).
//!
//! For each code page that MATSU Editor can write and Sakura converts with Windows, it calls
//! `WideCharToMultiByte` with the flags Sakura uses for that page on every character from U+0000 to
//! U+10FEFF (the surrogates are not characters; U+10FF00.. are MATSU's stand-ins for invalid
//! bytes). A character goes into the table when both hold: MATSU Editor's exact encoder cannot
//! write it, and Windows did not write its default character (`lpUsedDefaultChar` is false). Where
//! both write a character but with different bytes, nothing is changed; the count is in the
//! report.
//!
//! The measurement is MATSU's own. No table of Microsoft, Unicode or ICU is read (the user's
//! decision of 2026-11-29).

mod read;
mod win32;

#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::fs;

use matsu_core::encoding::bestfit::{self, passes_pairs_to_windows};
use matsu_core::encoding::winmap;
use matsu_core::encoding::{
    Encoding, best_fit_measured_pages, best_fit_rejected_before_windows, code_page_shape,
};

use crate::repository_root;

/// Where the best-fit table files are, from the repository root.
pub(crate) const DATA_DIR: &str = "crates/matsu-core/src/encoding/bestfit";
/// Where the files of the characters that are written differently are.
pub(crate) const WRITE_DIR: &str = "crates/matsu-core/src/encoding/winmap/write";
/// Where the files of the byte sequences that are read differently are.
pub(crate) const READ_DIR: &str = "crates/matsu-core/src/encoding/winmap/read";

/// The three kinds of table file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// What Windows writes for a character that MATSU Editor cannot write.
    BestFit,
    /// What Windows writes for a character that MATSU Editor writes to other bytes.
    Write,
    /// What Windows reads where MATSU Editor reads other text or nothing.
    Read,
}

impl Kind {
    pub(crate) const ALL: [Kind; 3] = [Kind::BestFit, Kind::Write, Kind::Read];

    pub(crate) fn dir(self) -> &'static str {
        match self {
            Kind::BestFit => DATA_DIR,
            Kind::Write => WRITE_DIR,
            Kind::Read => READ_DIR,
        }
    }

    /// The code pages that have a file of this kind in `matsu-core`, as compiled in.
    #[cfg(test)]
    pub(crate) fn embedded(self) -> &'static [u16] {
        match self {
            Kind::BestFit => bestfit::embedded_pages(),
            Kind::Write | Kind::Read => winmap::APPLIED_PAGES,
        }
    }
}

/// A table file that the measurement makes.
pub(crate) struct TableFile {
    pub(crate) kind: Kind,
    pub(crate) page: u16,
    pub(crate) text: String,
}

/// `WC_SEPCHARS`: the flag `CCodePage` passes (`nToMultiByteFlags`, CCodePage.cpp line 24).
const WC_SEPCHARS: u32 = 0x20;
/// `ERROR_INVALID_FLAGS`.
const ERROR_INVALID_FLAGS: u32 = 1004;
/// The last code point that is measured: the stand-ins start at U+10FF00.
const LAST_CODE_POINT: u32 = 0x10_FEFF;
/// How many characters whose bytes differ the report lists for a page.
const EXAMPLES: usize = 8;

impl PageResult {
    /// The default character of the code page: one byte, or two when the second is not 0
    /// (`CPINFO.DefaultChar` has room for two).
    fn default_bytes(&self) -> &[u8] {
        let length = if self.default_char[1] == 0 { 1 } else { 2 };
        &self.default_char[..length]
    }
}

/// What was measured for one code page.
pub(crate) struct PageResult {
    pub(crate) page: u16,
    /// Why nothing was measured, if so.
    pub(crate) skipped: Option<String>,
    /// The flags Sakura passes, and the flags the calls used (Windows refuses `WC_SEPCHARS`).
    requested_flags: u32,
    flags: u32,
    asked_default: bool,
    default_char: [u8; 2],
    max_char_size: u32,
    /// The entries of the table, in code point order.
    pub(crate) entries: Vec<(char, Vec<u8>)>,
    /// The characters that both write, to different bytes (an entry of `winmap/write`), in code
    /// point order. Empty for the pages that MATSU Editor reads and writes with its own code
    /// (932 and 1252), which are only counted.
    pub(crate) write_entries: Vec<(char, Vec<u8>)>,
    /// The reading direction.
    pub(crate) read: read::ReadResult,
    /// Characters above U+FFFF that Windows approximates for a page where Sakura does not ask.
    pairs_not_asked: usize,
    /// Characters from the BMP and from the other planes that went into the table.
    bmp_entries: usize,
    pair_entries: usize,
    /// Both encoders write the character, with the same bytes / with different bytes.
    same: u64,
    differ: u64,
    differ_examples: Vec<String>,
    /// Windows wrote its default character.
    default_written: u64,
    /// Windows wrote its default character, and MATSU Editor's exact encoder writes the
    /// character: the characters that MATSU writes and Windows does not (only the pages of
    /// `code_page_shape`).
    pub(crate) rejected: Vec<char>,
    /// Of those, the ones whose bytes the reading table reads as another character: they go
    /// into `write_entries` with the default character.
    rejected_and_read_differently: u64,
    /// The call failed.
    failed: u64,
    /// The BMP entries whose bytes are not what Sakura can write (see `odd_bytes`).
    odd: Vec<String>,
}

/// Everything that was measured: the files that would be written and the report.
pub(crate) struct Measured {
    pub(crate) windows: (u32, u32, u32),
    pub(crate) pages: Vec<PageResult>,
}

impl Measured {
    /// The file of each page and kind that has entries.
    pub(crate) fn files(&self) -> Vec<TableFile> {
        let (major, minor, build) = self.windows;
        let mut files = Vec::new();
        for result in &self.pages {
            let top = |what: &str| {
                vec![
                    format!("# MATSU Editor {what}, measured on Windows. Do not edit by hand."),
                    "# generator: cargo xtask bestfit".to_string(),
                    format!("# windows: {major}.{minor}.{build} (major.minor.build)"),
                ]
            };
            if !result.entries.is_empty() {
                let mut header = top("best-fit table");
                header.push(format!(
                    "# WideCharToMultiByte flags: {:#x}{}{}; default character: {}",
                    result.flags,
                    if result.flags == result.requested_flags {
                        String::new()
                    } else {
                        format!(
                            " (Sakura passes {:#x}; Windows refuses it with ERROR_INVALID_FLAGS and Sakura calls again with 0, CCodePage.cpp line 471)",
                            result.requested_flags
                        )
                    },
                    if result.asked_default {
                        ""
                    } else {
                        " (lpUsedDefaultChar refused: the default character is told by its bytes)"
                    },
                    hex(result.default_bytes()),
                ));
                header.push(format!("# entries: {}", result.entries.len()));
                files.push(TableFile {
                    kind: Kind::BestFit,
                    page: result.page,
                    text: bestfit::format(result.page, &header, &result.entries),
                });
            }
            let applied = winmap::APPLIED_PAGES.contains(&result.page);
            if applied && !result.write_entries.is_empty() {
                let mut header =
                    top("table of characters written to other bytes than encoding_rs does");
                header.push(format!(
                    "# WideCharToMultiByte flags: {:#x}; entries: {}",
                    result.flags,
                    result.write_entries.len()
                ));
                files.push(TableFile {
                    kind: Kind::Write,
                    page: result.page,
                    text: bestfit::format(result.page, &header, &result.write_entries),
                });
            }
            if applied && !result.read.entries.is_empty() {
                let mut header = top("table of bytes read differently from encoding_rs");
                header.push(
                    "# MultiByteToWideChar flags: 0 (Sakura's nToWideCharFlags); valid = also ok with MB_ERR_INVALID_CHARS"
                        .to_string(),
                );
                header.push(
                    "# a line is `<code point> <byte>`: the byte is read as the character"
                        .to_string(),
                );
                header.push(format!("# entries: {}", result.read.entries.len()));
                // One line per character, as in the other tables (a code page of `APPLIED_PAGES`
                // has one byte per character).
                let mut lines: Vec<(char, Vec<u8>)> = result
                    .read
                    .entries
                    .iter()
                    .map(|(bytes, text)| {
                        let mut chars = text.chars();
                        match (chars.next(), chars.next(), bytes.len()) {
                            (Some(c), None, 1) => (c, bytes.clone()),
                            _ => panic!(
                                "code page {}: {bytes:02X?} is not one byte and one character",
                                result.page
                            ),
                        }
                    })
                    .collect();
                lines.sort();
                files.push(TableFile {
                    kind: Kind::Read,
                    page: result.page,
                    text: bestfit::format(result.page, &header, &lines),
                });
            }
        }
        files
    }

    /// The code pages that have a file of `kind`, as the `embedded!` list wants them.
    pub(crate) fn embedded_pages(&self, kind: Kind) -> Vec<u16> {
        self.files()
            .iter()
            .filter(|file| file.kind == kind)
            .map(|file| file.page)
            .collect()
    }

    /// A report of the whole measurement, for the pull request.
    pub(crate) fn report(&self) -> String {
        let (major, minor, build) = self.windows;
        let mut out = format!("Windows {major}.{minor}.{build}\n\n");
        for result in &self.pages {
            let _ = writeln!(out, "== code page {}", result.page);
            if let Some(why) = &result.skipped {
                let _ = writeln!(out, "skipped: {why}\n");
                continue;
            }
            let _ = writeln!(
                out,
                "flags {:#x} (Sakura passes {:#x}), lpUsedDefaultChar {}, default character {}, longest character {} byte(s)",
                result.flags,
                result.requested_flags,
                if result.asked_default {
                    "asked"
                } else {
                    "refused"
                },
                hex(result.default_bytes()),
                result.max_char_size
            );
            let _ = writeln!(
                out,
                "entries {} (BMP {}, above U+FFFF {}), above U+FFFF approximated but not asked by Sakura {}",
                result.entries.len(),
                result.bmp_entries,
                result.pair_entries,
                result.pairs_not_asked
            );
            let _ = writeln!(
                out,
                "both write it: same bytes {}, different bytes {}; Windows wrote the default character {}; call failed {}",
                result.same, result.differ, result.default_written, result.failed
            );
            for example in &result.differ_examples {
                let _ = writeln!(out, "  differs: {example}");
            }
            let read = &result.read;
            if let Some(why) = &read.skipped {
                let _ = writeln!(out, "reading: skipped: {why}");
            } else if code_page_shape(result.page).is_some() {
                let _ = writeln!(
                    out,
                    "reading: same {}, differs {}, only Windows reads it {}, only MATSU reads it {}, neither {}, Windows' default character {}, not scalar {}, differs at an ASCII byte {}; entries {}",
                    read.same,
                    read.differ,
                    read.matsu_missing,
                    read.windows_missing,
                    read.both_invalid,
                    read.default_read,
                    read.not_scalar,
                    read.ascii_differs,
                    read.entries.len()
                );
                for example in &read.examples {
                    let _ = writeln!(out, "  reading {example}");
                }
            }
            let _ = writeln!(
                out,
                "writing to other bytes: {} entr(ies) in winmap/write; MATSU writes it and Windows writes its default character: {} (of which read differently now, and written as the default character: {}){}",
                result.write_entries.len(),
                result.rejected.len(),
                result.rejected_and_read_differently,
                result
                    .rejected
                    .iter()
                    .take(EXAMPLES)
                    .map(|c| format!(" U+{:04X}", *c as u32))
                    .collect::<String>()
            );
            for odd in &result.odd {
                let _ = writeln!(out, "  odd: {odd}");
            }
            out.push('\n');
        }
        out
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The flags Sakura converts `page` with: `MyWideCharToMultiByte_JP` (932) and `CLatin1` (1252) pass
/// 0; `CCodePage` passes `WC_SEPCHARS` except where the code page needs 0 (`GetMultiByteFlgas`:
/// 54936 is the one of ours).
fn sakura_flags(page: u16) -> u32 {
    match page {
        932 | 1252 | 54936 => 0,
        _ => WC_SEPCHARS,
    }
}

/// How `WideCharToMultiByte` is called for a page.
struct Setup {
    flags: u32,
    asked_default: bool,
}

/// Finds out how to call Windows for `page`: Sakura's flags, and retried the way
/// `CCodePage::WideCharToMultiByte2` does (flags 0 after `ERROR_INVALID_FLAGS`), then without
/// `lpUsedDefaultChar`.
fn probe(page: u16) -> Result<Setup, String> {
    let sample = [u16::from(b'A')];
    let mut setup = Setup {
        flags: sakura_flags(page),
        asked_default: true,
    };
    let mut last = 0;
    for _ in 0..3 {
        match win32::convert(u32::from(page), setup.flags, &sample, setup.asked_default) {
            Ok(_) => return Ok(setup),
            Err(ERROR_INVALID_FLAGS) if setup.flags != 0 => setup.flags = 0,
            Err(error) if setup.asked_default => {
                last = error;
                setup.asked_default = false;
            }
            Err(error) => return Err(format!("WideCharToMultiByte fails (error {error})")),
        }
    }
    Err(format!("WideCharToMultiByte fails (error {last})"))
}

/// Measures one code page.
fn measure_page(page: u16) -> PageResult {
    let mut result = PageResult {
        page,
        skipped: None,
        requested_flags: sakura_flags(page),
        flags: 0,
        asked_default: true,
        default_char: [0; 2],
        max_char_size: 0,
        entries: Vec::new(),
        write_entries: Vec::new(),
        read: read::ReadResult::default(),
        pairs_not_asked: 0,
        bmp_entries: 0,
        pair_entries: 0,
        same: 0,
        differ: 0,
        differ_examples: Vec::new(),
        default_written: 0,
        rejected: Vec::new(),
        rejected_and_read_differently: 0,
        failed: 0,
        odd: Vec::new(),
    };
    let number = u32::from(page);
    if !win32::is_valid_code_page(number) {
        result.skipped = Some("Windows has no such code page (IsValidCodePage)".into());
        return result;
    }
    let Some(info) = win32::code_page_info(number) else {
        result.skipped = Some("GetCPInfo fails".into());
        return result;
    };
    result.default_char = info.default_char;
    result.max_char_size = info.max_char_size;
    let setup = match probe(page) {
        Ok(setup) => setup,
        Err(why) => {
            result.skipped = Some(why);
            return result;
        }
    };
    result.flags = setup.flags;
    result.asked_default = setup.asked_default;
    let Some(encoding) = Encoding::from_sakura_code(i32::from(page)) else {
        result.skipped = Some("MATSU Editor has no such code page".into());
        return result;
    };
    let codec = encoding.codec();
    let shape = code_page_shape(page);
    if let Some(shape) = shape {
        result.read = read::measure_read(page, shape, &info.leads);
    }
    let default_bytes = result.default_bytes().to_vec();
    let mut text = String::new();
    let mut ours = Vec::new();
    for code in (0..=0xFFFFu32)
        .filter(|code| !(0xD800..0xE000).contains(code))
        .chain(0x1_0000..=LAST_CODE_POINT)
    {
        let c = char::from_u32(code).expect("surrogates are filtered out");
        let mut units = [0u16; 2];
        let units = c.encode_utf16(&mut units);
        let converted = match win32::convert(number, setup.flags, units, setup.asked_default) {
            Ok(converted) => converted,
            Err(_) => {
                result.failed += 1;
                continue;
            }
        };
        let used_default = if setup.asked_default {
            converted.used_default
        } else {
            converted.as_slice() == default_bytes.as_slice()
        };
        if used_default {
            result.default_written += 1;
            if shape.is_some() && !best_fit_rejected_before_windows(page, c) {
                text.clear();
                text.push(c);
                ours.clear();
                if codec.encode_exact(&text, &mut ours).is_ok() && ours != default_bytes {
                    result.rejected.push(c);
                    // MATSU Editor writes bytes that it now reads as another character (the
                    // reading table changed them): write what Windows writes, its default
                    // character, which `encode` reports as a loss.
                    if reads_differently(&result.read, &ours, c) {
                        result.write_entries.push((c, default_bytes.clone()));
                        result.rejected_and_read_differently += 1;
                    }
                }
            }
            continue;
        }
        if best_fit_rejected_before_windows(page, c) {
            // Sakura does not ask Windows for this character (`IsWctombcNonroundtrip`).
            continue;
        }
        // The exact encoder allocates a report for a character it refuses; only the characters
        // that Windows approximates get here (a few hundred to a few thousand per page, not the
        // 1.1M that are tried), so a cheaper check is not worth a method of `Codec`. The whole
        // measurement takes about 10 s on the Windows ARM64 host.
        text.clear();
        text.push(c);
        ours.clear();
        if codec.encode_exact(&text, &mut ours).is_ok() {
            if ours == converted.as_slice() {
                result.same += 1;
            } else {
                result.differ += 1;
                if shape.is_some() {
                    result
                        .write_entries
                        .push((c, converted.as_slice().to_vec()));
                }
                if result.differ_examples.len() < EXAMPLES {
                    result.differ_examples.push(format!(
                        "U+{code:04X} Windows {} MATSU {}",
                        hex(converted.as_slice()),
                        hex(&ours)
                    ));
                }
            }
            continue;
        }
        let is_pair = code > 0xFFFF;
        if is_pair && !passes_pairs_to_windows(page) {
            result.pairs_not_asked += 1;
            continue;
        }
        if is_pair {
            result.pair_entries += 1;
        } else {
            result.bmp_entries += 1;
        }
        if let Some(odd) = odd_bytes(page, code, converted.as_slice()) {
            result.odd.push(odd);
        }
        result.entries.push((c, converted.as_slice().to_vec()));
    }
    result
}

/// Whether the reading table of the page reads `bytes` as other text than `c`.
fn reads_differently(read: &read::ReadResult, bytes: &[u8], c: char) -> bool {
    read.entries
        .binary_search_by(|(entry, _)| (entry.len(), entry.as_slice()).cmp(&(bytes.len(), bytes)))
        .is_ok_and(|index| read.entries[index].1.chars().ne([c]))
}

/// A note for an entry of code page 932 that EUC and ISO-2022-JP do not take (they write `?`):
/// a single byte that is neither ASCII nor half-width katakana. Shift_JIS writes it.
fn odd_bytes(page: u16, code: u32, bytes: &[u8]) -> Option<String> {
    if page != 932 {
        return None;
    }
    let ok = match *bytes {
        [b] => b < 0x80 || (0xA1..=0xDF).contains(&b),
        [lead, trail] => {
            ((0x81..=0x9F).contains(&lead) || (0xE0..=0xFC).contains(&lead))
                && (0x40..=0xFC).contains(&trail)
                && trail != 0x7F
        }
        _ => false,
    };
    (!ok).then(|| {
        format!(
            "U+{code:04X} -> {}: Shift_JIS writes it, EUC and ISO-2022-JP do not",
            hex(bytes)
        )
    })
}

/// Measures every code page of [`best_fit_measured_pages`].
pub(crate) fn measure() -> Measured {
    Measured {
        windows: win32::windows_version(),
        pages: best_fit_measured_pages()
            .into_iter()
            .map(measure_page)
            .collect(),
    }
}

#[cfg(test)]
/// The lines of a table file that count: not the comments (the header holds the Windows version,
/// which differs between machines).
pub(crate) fn body(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// `cargo xtask bestfit`: measures and writes the files into the repository.
pub(crate) fn run() -> Result<(), String> {
    let measured = measure();
    let files = measured.files();
    for kind in Kind::ALL {
        let dir = repository_root().join(kind.dir());
        for file in files.iter().filter(|file| file.kind == kind) {
            let path = dir.join(format!("{}.txt", file.page));
            fs::write(&path, &file.text).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("wrote {}", path.display());
        }
        // A page that has no entries has no file.
        for result in &measured.pages {
            let path = dir.join(format!("{}.txt", result.page));
            let wanted = files
                .iter()
                .any(|file| file.kind == kind && file.page == result.page);
            if !wanted && path.exists() {
                fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                println!("removed {}", path.display());
            }
        }
    }
    print!("{}", measured.report());
    for (kind, list) in [
        (Kind::BestFit, "bestfit.rs"),
        (Kind::Write, "winmap.rs (write)"),
        (Kind::Read, "winmap.rs (read)"),
    ] {
        let pages: Vec<String> = measured
            .embedded_pages(kind)
            .iter()
            .map(u16::to_string)
            .collect();
        println!(
            "the embedded! list of crates/matsu-core/src/encoding/{list} must be: {}",
            pages.join(" ")
        );
    }
    Ok(())
}

#[cfg(test)]
/// Where the Windows test writes what it measured when it differs from the committed files.
pub(crate) fn measured_dir() -> std::path::PathBuf {
    repository_root().join("target").join("bestfit-measured")
}

#[cfg(test)]
/// The committed table file of `page` of `kind`, if there is one.
pub(crate) fn committed(kind: Kind, page: u16) -> Option<String> {
    fs::read_to_string(
        repository_root()
            .join(kind.dir())
            .join(format!("{page}.txt")),
    )
    .ok()
}

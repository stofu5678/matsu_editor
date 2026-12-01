//! Tests of opening and saving. They use real files in a private temporary folder.

use std::fs;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use super::*;
use crate::buffer::{BufferError, Pos};
use crate::encoding::Certainty;

// ---- helpers ----

/// A folder that is removed at the end of the test.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("matsu-file-test-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let p = self.path(name);
        fs::write(&p, bytes).unwrap();
        p
    }

    /// The names of the files in the folder, sorted.
    fn names(&self) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open_as(path: &Path, encoding: Encoding) -> TextFile {
    open_ext(path, encoding, false)
}

/// Opens with the setting `bEnableExtEol` (NEL, LS and PS as line endings) given.
fn open_ext(path: &Path, encoding: Encoding, ext_eol: bool) -> TextFile {
    let options = OpenOptions {
        encoding: Some(encoding),
        ext_eol,
        ..OpenOptions::default()
    };
    open_file(path, &options).unwrap()
}

fn text(file: &TextFile) -> String {
    file.document
        .text_between(Pos::new(0, 0), Pos::new(usize::MAX, 0))
        .unwrap()
}

fn save(file: &mut TextFile, options: &SaveOptions) -> SaveReport {
    file.save(options, &mut no_progress).unwrap()
}

fn save_keep(file: &mut TextFile) -> SaveReport {
    let options = SaveOptions::keep(file);
    save(file, &options)
}

fn encode(encoding: Encoding, text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    encoding.codec().encode(text, &mut out).unwrap();
    out
}

/// A text every encoding can write, with CR LF line endings and no ending on the last line.
fn sample(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Latin1 => "\u{e9}t\u{e9} na\u{ef}ve\r\nsecond\r\nlast",
        _ => "\u{65e5}\u{672c}\u{8a9e} abc\r\n\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}\r\nlast",
    }
}

mod attributes;
mod chunks;
mod encodings;
mod failures;
mod long_lines;
mod open;
mod ranged;

use encodings::save_as;
use ranged::{all_lines, huge_options, open_ranged_done, ranged_text};

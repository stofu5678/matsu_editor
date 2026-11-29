//! The search of a document that is read by a scan, and looked at in its bytes before its lines
//! are decoded (ADR-0020, chapter 5), finds what the search over `Document::line` finds: the
//! same matches, in the same order, with the same positions, the same progress and the same
//! cancelling. The old way is written out here as the reference.

use std::io;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::find::{Subject, match_line};
use super::*;
use crate::buffer::{
    Document, EncodingCodec, MemorySource, Pos, ScanOptions, Source, TEST_WINDOW, scan_blocks,
};
use crate::encoding::Encoding;

fn cased(pattern: &str) -> PlainMatcher {
    PlainMatcher::new(
        pattern,
        PlainOptions {
            match_case: true,
            whole_word: false,
        },
    )
}

fn next(doc: &Document, m: &dyn Matcher, line: usize, col: usize, wrap: bool) -> Option<Found> {
    find(
        doc,
        m,
        Pos::new(line, col),
        Direction::Forward,
        wrap,
        &mut Control::new(),
    )
    .unwrap()
}

fn encode(enc: Encoding, text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    enc.codec().encode(text, &mut out).unwrap();
    out
}

/// A document over `bytes` as the scan of a huge file makes it (blocks of `block` bytes).
fn ranged_over(source: impl Source + 'static, enc: Encoding, block: usize) -> Document {
    let index = scan_blocks(
        Arc::new(source),
        Arc::new(EncodingCodec(enc)),
        ScanOptions {
            block_size: block,
            window_blocks: 3,
            ..ScanOptions::default()
        },
        |_| ControlFlow::Continue(()),
    )
    .unwrap();
    Document::from_block_index(index).unwrap()
}

fn ranged(text: &str, enc: Encoding, block: usize) -> Document {
    ranged_over(MemorySource::new(encode(enc, text)), enc, block)
}

/// Text that has the needles of the tests: in the middle of lines, at their edges, in both cases,
/// twice in a line, across a line ending, and in Japanese.
fn sample(eol: &str) -> String {
    let words = [
        "abc",
        "ABC",
        "aBc",
        "abcabc",
        "ab",
        "cd",
        "xabcx",
        "日本語",
        "あいう",
        "いう",
        "k",
        "K",
        "abx",
        "a",
        "",
        " ",
        "word abc word",
        "abc.",
        ".abc",
        "_abc",
        "テスト",
    ];
    let mut out = String::new();
    let mut seed = 12345u32;
    for line in 0..120 {
        let n = 1 + (line % 5);
        for _ in 0..n {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            out.push_str(words[(seed >> 16) as usize % words.len()]);
            if seed & 0x100 != 0 {
                out.push(' ');
            }
        }
        // A needle that is split by a line ending.
        if line % 17 == 3 {
            out.push_str("ab");
            out.push_str(eol);
            out.push_str("cd");
        }
        out.push_str(eol);
    }
    // The last line has no line ending.
    out.push_str("the end abc");
    out
}

fn reference_forward(
    doc: &Document,
    m: &dyn Matcher,
    line: usize,
    col: usize,
    end_line: usize,
    wrapped: bool,
) -> Option<Found> {
    for i in line..end_line {
        let Some(l) = doc.line(i).unwrap() else {
            break;
        };
        let start = if i == line { col } else { 0 };
        if let Some(found) = match_line(m, i, l, start, wrapped).unwrap() {
            return Some(found);
        }
    }
    None
}

fn reference_find(doc: &Document, m: &dyn Matcher, from: Pos, wrap: bool) -> Option<Found> {
    let count = doc.line_count();
    reference_forward(doc, m, from.line, from.col, count, false).or_else(|| {
        wrap.then(|| reference_forward(doc, m, 0, 0, (from.line + 1).min(count), true))
            .flatten()
    })
}

fn reference_all(doc: &Document, m: &dyn Matcher) -> Vec<Found> {
    let mut out = Vec::new();
    for i in 0..doc.line_count() {
        let l = doc.line(i).unwrap().unwrap();
        let subject = Subject::new(l, m.sees_line_ending());
        if !subject.can_start_at(0) {
            continue;
        }
        for hit in m.find_all_from(&subject.text, subject.body, 0).unwrap() {
            out.push(Found::new(i, hit, false, &subject));
        }
    }
    out
}

fn reference_lines(doc: &Document, m: &dyn Matcher) -> Vec<usize> {
    (0..doc.line_count())
        .filter(|&i| find_in_line(doc, m, i, 0, false).unwrap().is_some())
        .collect()
}

fn matchers(needle: &str) -> Vec<(String, Box<dyn Matcher>)> {
    let mut out: Vec<(String, Box<dyn Matcher>)> = Vec::new();
    for match_case in [true, false] {
        for whole_word in [false, true] {
            out.push((
                format!("{needle:?} case {match_case} word {whole_word}"),
                Box::new(PlainMatcher::new(
                    needle,
                    PlainOptions {
                        match_case,
                        whole_word,
                    },
                )),
            ));
        }
    }
    out
}

/// Checks every way of searching `doc` for `m` against the reference.
fn check(doc: &Document, m: &dyn Matcher, what: &str) {
    let count = doc.line_count();
    assert_eq!(
        find_all(doc, m, None, Control::new())
            .collect::<Result<Vec<_>, _>>()
            .unwrap(),
        reference_all(doc, m),
        "find_all, {what}"
    );
    assert_eq!(
        matching_lines(doc, m, &mut Control::new()).unwrap(),
        reference_lines(doc, m),
        "matching_lines, {what}"
    );
    let starts = [
        Pos::new(0, 0),
        Pos::new(0, 3),
        Pos::new(1, 0),
        Pos::new(7, 2),
        Pos::new(count / 2, 0),
        Pos::new(count / 2, 5),
        Pos::new(count.saturating_sub(1), 0),
        Pos::new(count.saturating_sub(1), 4),
        Pos::new(count, 0),
    ];
    for from in starts {
        for wrap in [false, true] {
            let got = find(doc, m, from, Direction::Forward, wrap, &mut Control::new()).unwrap();
            assert_eq!(
                got,
                reference_find(doc, m, from, wrap),
                "{what} from {from:?} wrap {wrap}"
            );
        }
    }
    // A range, as the replacement of a selection searches.
    let range = Pos::new(count / 3, 2)..Pos::new(count / 3 * 2, 1);
    let got = find_all(doc, m, Some(range.clone()), Control::new())
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let expected: Vec<Found> = reference_all(doc, m)
        .into_iter()
        .filter(|f| f.start >= range.start && f.end <= range.end)
        .collect();
    assert_eq!(got, expected, "find_all in a range, {what}");
}

const NEEDLES: [&str; 9] = [
    "abc",
    "ABC",
    "bc",
    "a",
    "日本",
    "あいう",
    "k",
    "abcd",
    "word abc",
];
const ENCODINGS: [Encoding; 5] = [
    Encoding::Utf8,
    Encoding::ShiftJis,
    Encoding::Utf16Le,
    Encoding::Utf16Be,
    Encoding::EucJp,
];

#[test]
fn the_search_of_a_scanned_file_finds_what_the_search_over_lines_finds() {
    for enc in ENCODINGS {
        for eol in ["\n", "\r\n"] {
            let text = sample(eol);
            for (block, window) in [(64, 16), (64, 40), (200, 1 << 20)] {
                TEST_WINDOW.with(|w| w.set(window));
                let doc = ranged(&text, enc, block);
                assert!(doc.is_ranged());
                for needle in NEEDLES {
                    for (name, m) in matchers(needle) {
                        check(
                            &doc,
                            &*m,
                            &format!("{enc:?} {eol:?} window {window} {name}"),
                        );
                    }
                }
            }
        }
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn an_edited_scanned_file_is_searched_as_the_file_it_is() {
    let text = sample("\n");
    for enc in [Encoding::Utf8, Encoding::ShiftJis, Encoding::Utf16Le] {
        TEST_WINDOW.with(|w| w.set(24));
        let mut doc = ranged(&text, enc, 64);
        // Typed text in the middle of a line, text typed at a line start, a deletion that joins two
        // lines and a needle that is half of the original and half of what was typed.
        doc.insert(Pos::new(10, 2), "abc typed ABC").unwrap();
        doc.insert(Pos::new(40, 0), "ab").unwrap();
        doc.delete(Pos::new(60, 1), Pos::new(61, 1)).unwrap();
        doc.insert(Pos::new(80, 1), "あいう\nabc").unwrap();
        doc.delete(Pos::new(100, 0), Pos::new(100, 2)).unwrap();
        for needle in ["abc", "ABC", "ab", "bc", "あいう", "日本"] {
            for (name, m) in matchers(needle) {
                check(&doc, &*m, &format!("{enc:?} edited {name}"));
            }
        }
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn a_needle_that_is_split_by_an_edit_is_found() {
    // "ab" and "cd" are far apart in the file; deleting the text between them makes "abcd".
    let text = format!("ab{}cd\nrest\n", "x".repeat(300));
    for enc in [Encoding::Utf8, Encoding::Utf16Le, Encoding::ShiftJis] {
        TEST_WINDOW.with(|w| w.set(32));
        let mut doc = ranged(&text, enc, 64);
        doc.delete(Pos::new(0, 2), Pos::new(0, 302)).unwrap();
        let m = cased("abcd");
        let found = next(&doc, &m, 0, 0, false).unwrap_or_else(|| panic!("{enc:?}"));
        assert_eq!((found.start, found.end), (Pos::new(0, 0), Pos::new(0, 4)));
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn a_search_without_a_hit_counts_every_line_and_a_search_with_one_stops_there() {
    let text = sample("\n");
    for enc in ENCODINGS {
        TEST_WINDOW.with(|w| w.set(48));
        let doc = ranged(&text, enc, 64);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let mut ctl = Control::new()
            .with_interval(1)
            .with_progress(move |p| sink.lock().unwrap().push(p));
        let m = cased("not in the text");
        let none = find(
            &doc,
            &m,
            Pos::new(0, 0),
            Direction::Forward,
            false,
            &mut ctl,
        )
        .unwrap();
        assert!(none.is_none());
        let seen = seen.lock().unwrap();
        let last = seen.last().copied().unwrap();
        assert_eq!(last.lines_done, doc.line_count(), "{enc:?}");
        assert_eq!(last.lines_total, doc.line_count(), "{enc:?}");
        // The progress never goes back.
        assert!(seen.windows(2).all(|w| w[0].lines_done <= w[1].lines_done));
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn a_cancelled_search_of_a_scanned_file_stops() {
    let text = sample("\n");
    for enc in ENCODINGS {
        let doc = ranged(&text, enc, 64);
        for pattern in ["not in the text", "abc"] {
            let token = CancelToken::new();
            token.cancel();
            let m = cased(pattern);
            let mut ctl = Control::new().with_cancel(token.clone());
            let got = find(&doc, &m, Pos::new(0, 0), Direction::Forward, true, &mut ctl);
            assert!(
                matches!(got, Err(SearchError::Cancelled)),
                "{enc:?} {pattern}"
            );
            let all: Vec<_> = find_all(&doc, &m, None, Control::new().with_cancel(token)).collect();
            assert!(matches!(all.first(), Some(Err(SearchError::Cancelled))));
        }
    }
}

/// A source that counts what is read from it.
#[derive(Debug)]
struct Counting {
    inner: MemorySource,
    reads: Arc<AtomicUsize>,
    bytes: Arc<AtomicUsize>,
}

impl Source for Counting {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn read(&self, start: u64, end: u64) -> io::Result<std::borrow::Cow<'_, [u8]>> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.bytes
            .fetch_add((end - start) as usize, Ordering::Relaxed);
        self.inner.read(start, end)
    }
}

#[test]
fn a_search_reads_windows_and_not_lines() {
    // 20 000 lines of 5 bytes.
    let text = "abcd\n".repeat(20_000);
    let (reads, bytes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let source = Counting {
        inner: MemorySource::new(text.clone().into_bytes()),
        reads: Arc::clone(&reads),
        bytes: Arc::clone(&bytes),
    };
    TEST_WINDOW.with(|w| w.set(4096));
    let doc = ranged_over(source, Encoding::Utf8, 4096);
    let lines = doc.line_count();
    assert_eq!(lines, 20_000);
    let windows = text.len().div_ceil(4096);

    // A needle that is not there: the bytes are looked at once, and no line is decoded.
    reads.store(0, Ordering::Relaxed);
    bytes.store(0, Ordering::Relaxed);
    let m = cased("zzz");
    let hits = find_all(&doc, &m, None, Control::new()).count();
    assert_eq!(hits, 0);
    // The reads are the windows, and the line index that reads its blocks again (one read each).
    assert!(
        reads.load(Ordering::Relaxed) <= 2 * windows + 4,
        "{}",
        reads.load(Ordering::Relaxed)
    );
    assert!(bytes.load(Ordering::Relaxed) <= 2 * text.len() + 4096 * 4);

    // A matcher that has no text to look for decodes the lines, from the windows: one read per
    // window and not one per line.
    #[derive(Debug)]
    struct Never;
    impl Matcher for Never {
        fn find_at(&self, _: &str, _: usize) -> Result<Option<Match>, MatcherError> {
            Ok(None)
        }
    }
    reads.store(0, Ordering::Relaxed);
    bytes.store(0, Ordering::Relaxed);
    assert_eq!(find_all(&doc, &Never, None, Control::new()).count(), 0);
    assert!(
        reads.load(Ordering::Relaxed) <= 2 * windows + 4,
        "{}",
        reads.load(Ordering::Relaxed)
    );
    assert!(bytes.load(Ordering::Relaxed) <= 2 * text.len() + 4096 * 4);
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn only_the_lines_with_the_bytes_are_decoded() {
    // One line in a thousand has the needle: a matcher that counts the lines it is given sees
    // those lines and no others.
    let mut text = String::new();
    for i in 0..5000 {
        text.push_str(if i % 1000 == 7 {
            "has needle\n"
        } else {
            "plain line\n"
        });
    }
    TEST_WINDOW.with(|w| w.set(512));
    for enc in [Encoding::Utf8, Encoding::Utf16Le, Encoding::ShiftJis] {
        let doc = ranged(&text, enc, 256);
        #[derive(Debug)]
        struct Counting(PlainMatcher, AtomicUsize);
        impl Matcher for Counting {
            fn find_at(&self, line: &str, start: usize) -> Result<Option<Match>, MatcherError> {
                // The matcher is asked again after a hit, from its end: count the lines.
                if start == 0 {
                    self.1.fetch_add(1, Ordering::Relaxed);
                }
                self.0.find_at(line, start)
            }
            fn literal(&self) -> Option<Literal<'_>> {
                self.0.literal()
            }
        }
        let m = Counting(cased("needle"), AtomicUsize::new(0));
        let hits = find_all(&doc, &m, None, Control::new()).count();
        assert_eq!(hits, 5, "{enc:?}");
        assert_eq!(m.1.load(Ordering::Relaxed), 5, "{enc:?}");
        // Without the text to look for, every line is given to the matcher.
        struct NoLiteral<'a>(&'a Counting);
        impl std::fmt::Debug for NoLiteral<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("NoLiteral")
            }
        }
        impl Matcher for NoLiteral<'_> {
            fn find_at(&self, line: &str, start: usize) -> Result<Option<Match>, MatcherError> {
                self.0.find_at(line, start)
            }
        }
        let before = m.1.load(Ordering::Relaxed);
        let hits = find_all(&doc, &NoLiteral(&m), None, Control::new()).count();
        assert_eq!(hits, 5, "{enc:?}");
        assert_eq!(m.1.load(Ordering::Relaxed) - before, 5000, "{enc:?}");
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));
}

#[test]
fn a_document_in_memory_is_searched_as_before() {
    let text = sample("\r\n");
    let doc = Document::from_utf8(text.into_bytes()).unwrap();
    assert!(!doc.is_ranged());
    for needle in NEEDLES {
        for (name, m) in matchers(needle) {
            check(&doc, &*m, &name);
        }
    }
}

#[test]
fn what_the_byte_needle_may_miss_is_not_given() {
    // A char that folds to an ASCII letter and is no ASCII: the Kelvin sign folds to k.
    let folding_to_ascii: Vec<char> = (0x80u32..=0xFFFF)
        .filter_map(char::from_u32)
        .filter(|&c| fold_char(c).is_ascii())
        .collect();
    assert_eq!(folding_to_ascii, ['\u{212A}']);
    for enc in ENCODINGS {
        assert!(enc.byte_needle("kk", true).is_none(), "{enc:?}");
        assert!(enc.byte_needle("あ", true).is_none(), "{enc:?}");
        assert!(enc.byte_needle("", false).is_none());
    }
    // A text that is not ASCII is found only in the encodings that can say its bytes.
    assert!(Encoding::Utf8.byte_needle("あ", false).is_some());
    assert!(Encoding::Utf16Le.byte_needle("あ", false).is_some());
    assert!(Encoding::ShiftJis.byte_needle("あ", false).is_none());
    assert!(Encoding::ShiftJis.byte_needle("abc", true).is_some());
    // Encodings that keep a state, or that do not write a letter as its own byte.
    for enc in [
        Encoding::Jis,
        Encoding::Utf7,
        Encoding::Utf32Le,
        Encoding::Cesu8,
    ] {
        assert!(enc.byte_needle("abc", false).is_none(), "{enc:?}");
    }
    // The stand-in of an invalid byte is no text of the file.
    let stand_in = char::from_u32(crate::buffer::INVALID_BYTE_BASE + 0x80).unwrap();
    assert!(
        Encoding::Utf8
            .byte_needle(&stand_in.to_string(), false)
            .is_none()
    );
}

#[test]
fn the_bytes_of_a_text_are_the_bytes_of_the_file() {
    // For every encoding that gives bytes: the bytes that the encoder writes for a text are
    // found by the needle of the text (and, folded, the other case too).
    for enc in ENCODINGS {
        for text in ["abc", "Abc", "z9 .", "日本語", "あ"] {
            let Some(needle) = enc.byte_needle(text, false) else {
                continue;
            };
            let mut bytes = b"..".to_vec();
            bytes.extend(encode(enc, text));
            bytes.extend_from_slice(b"..");
            assert!(needle.find(&bytes).is_some(), "{enc:?} {text:?}");
        }
        let folded = enc.byte_needle("abc", true).unwrap();
        for text in ["abc", "ABC", "aBc"] {
            assert!(
                folded.find(&encode(enc, text)).is_some(),
                "{enc:?} {text:?}"
            );
        }
        assert!(folded.find(&encode(enc, "abx")).is_none());
    }
}

/// By hand: `cargo test --release -p matsu-core --lib -- --ignored --nocapture measure_a_document`.
/// The search of a document in memory, which has no needle to look for: the old way (a line at a
/// time through `Document::line`) and the way of `find_all`, on the same document.
#[test]
#[ignore = "a measurement"]
fn measure_a_document_in_memory() {
    use std::time::Instant;
    let mut text = String::new();
    while text.len() < 200 << 20 {
        text.push_str("some text on the line, with 日本語 in it, and a few more words\n");
    }
    let doc = Document::from_utf8(text.into_bytes()).unwrap();
    let m = cased("needle that is not there");
    let t = Instant::now();
    let old = reference_all(&doc, &m).len();
    let old_time = t.elapsed();
    let t = Instant::now();
    let new = find_all(&doc, &m, None, Control::new()).count();
    let new_time = t.elapsed();
    println!(
        "{} lines: {old} hits in {old_time:?} through Document::line, {new} hits in {new_time:?} through find_all",
        doc.line_count()
    );
}

/// A needle of a thousand `e` and a `t`, in a file that is a run of `e`: the rarest byte of the
/// needle (the last `e`) is at every place, and a quick search would compare a thousand bytes at
/// each. The work is counted in bytes compared, and the stop is looked at once for each window.
#[test]
fn a_run_of_the_needles_byte_costs_a_few_comparisons_for_each_byte_and_a_stop_for_each_window() {
    let needle_text = format!("{}te", "e".repeat(1000));
    let size = 256 * 1024;
    let window = 4096;
    for enc in [Encoding::Utf8, Encoding::Utf16Le, Encoding::ShiftJis] {
        for fold in [false, true] {
            let needle = enc.byte_needle(&needle_text, fold).unwrap();
            let bytes = encode(enc, &"e".repeat(size));
            let (found, work) = needle.find_counting(&bytes);
            assert!(found.is_none());
            assert!(work <= 20 * bytes.len(), "{enc:?} fold {fold}: {work}");

            // Through a scan of the document: the probe returns about once for each window.
            TEST_WINDOW.with(|w| w.set(window));
            let doc = ranged(&"e".repeat(size), enc, 4096);
            let mut scan = doc.line_scan(0).unwrap();
            let (mut clears, mut ends) = (0, 0);
            loop {
                match scan.probe(&needle).unwrap() {
                    crate::buffer::Probe::Clear { .. } => clears += 1,
                    crate::buffer::Probe::End => {
                        ends += 1;
                        break;
                    }
                    crate::buffer::Probe::Hit => panic!("no needle here"),
                }
            }
            TEST_WINDOW.with(|w| w.set(1 << 20));
            assert_eq!(ends, 1);
            let bytes_len = bytes.len();
            // The window is at least two needles long, so it is larger than the 4096 asked for.
            let window = window.max(2 * needle.len());
            assert!(
                clears + 1 >= bytes_len / (window + 64),
                "{enc:?} fold {fold}: {clears} probes for {bytes_len} bytes"
            );
        }
    }
}

/// A text with a line ending is never given to the prefilter: it would be compared whole at each
/// place of the bytes and refused by the matcher, which sees one line. The results are those of
/// the search over lines, for the ending at the start, in the middle and at the end.
#[test]
fn a_pattern_with_a_line_ending_is_not_narrowed_and_finds_what_it_found() {
    for eol in ["\n", "\r\n"] {
        let text = format!("a{eol}b{eol}a{eol}a{eol}xabc{eol}abc{eol}{eol}end");
        for enc in [Encoding::Utf8, Encoding::Utf16Le, Encoding::ShiftJis] {
            TEST_WINDOW.with(|w| w.set(16));
            let doc = ranged(&text, enc, 64);
            for needle in [
                "\na",
                "a\n",
                "a\nb",
                "a\r\n",
                "\r\nabc",
                "abc\r",
                "\n",
                "\u{85}a",
                "a\u{2028}",
            ] {
                for (name, m) in matchers(needle) {
                    assert!(m.literal().is_none(), "{needle:?} {name}");
                    check(&doc, &*m, &format!("{enc:?} {eol:?} {name}"));
                }
            }
        }
    }
    TEST_WINDOW.with(|w| w.set(1 << 20));

    // The work: a pattern of 5000 lines on a file of `a` lines is refused at each line, and the
    // bytes are read once (windows), as for a matcher that has no text.
    let pattern = "a\n".repeat(5000);
    let m = cased(&pattern);
    assert!(m.literal().is_none());
    let text = "a\n".repeat(20_000);
    let (reads, bytes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let source = Counting {
        inner: MemorySource::new(text.clone().into_bytes()),
        reads: Arc::clone(&reads),
        bytes: Arc::clone(&bytes),
    };
    TEST_WINDOW.with(|w| w.set(4096));
    let doc = ranged_over(source, Encoding::Utf8, 4096);
    reads.store(0, Ordering::Relaxed);
    bytes.store(0, Ordering::Relaxed);
    assert_eq!(find_all(&doc, &m, None, Control::new()).count(), 0);
    TEST_WINDOW.with(|w| w.set(1 << 20));
    let windows = text.len().div_ceil(4096);
    assert!(reads.load(Ordering::Relaxed) <= 2 * windows + 4);
    assert!(bytes.load(Ordering::Relaxed) <= 2 * text.len() + 4096 * 4);
}

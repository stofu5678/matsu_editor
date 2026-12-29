//! Texts that are longer than those of any language here, for the tests that measure whether a dialog has room for a
//! language that is not translated yet (ADR-0036, stage 5). For the tests of other crates only (`test-util`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

static ON: AtomicBool = AtomicBool::new(false);

/// Makes every text of the process longer from now on, each word by 40 % ([`lengthened`]). As
/// [`set_language`](crate::set_language), it is for a test in a process of its own.
pub fn turn_on() {
    ON.store(true, Ordering::Relaxed);
}

fn applies(key: &str) -> bool {
    // the defaults of settings are values with a syntax, not texts
    ON.load(Ordering::Relaxed) && !key.starts_with("defaults-")
}

pub(crate) fn text(key: &'static str, text: &'static str) -> &'static str {
    static MADE: Mutex<Option<HashMap<(&str, &str), &str>>> = Mutex::new(None);
    if !applies(key) {
        return text;
    }
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    // by the text too: a key is asked for in more than one language
    made.get_or_insert_default()
        .entry((key, text))
        .or_insert_with(|| lengthened(text).leak())
}

pub(crate) fn text_with(key: &str, text: String) -> String {
    if applies(key) {
        lengthened(&text)
    } else {
        text
    }
}

/// `text` with 40 % more letters in each word of Latin letters. An access key at the end and the blanks stay: a text
/// wraps where it did.
fn lengthened(text: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let end = |word: &mut String, out: &mut String| {
        let count = word.len();
        let more = if count < 2 {
            0
        } else {
            (count * 4).div_ceil(10)
        };
        let (first, last) = word.split_at(count / 2);
        out.push_str(first);
        out.push_str(&"e".repeat(more));
        out.push_str(last);
        word.clear();
    };
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            word.push(c);
        } else {
            end(&mut word, &mut out);
            out.push(c);
        }
    }
    end(&mut word, &mut out);
    out
}

#[test]
fn every_word_gets_longer_by_two_fifths() {
    assert_eq!(lengthened("Save(S)"), "Saeeve(S)");
    assert_eq!(lengthened("Find what:"), "Fieend wheeat:");
}

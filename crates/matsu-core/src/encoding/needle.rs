//! Looking for a text in the raw bytes of a file, before the bytes are decoded (ADR-0020,
//! chapter 5, "a plain search finds candidates first").
//!
//! A [`ByteNeedle`] is a list of byte classes: the bytes a text takes in an encoding, where a
//! class has two members when ASCII case is ignored. It is a filter, not a matcher: the bytes
//! of a match of the text are always found, but bytes that are found may be no match (the
//! trail byte of a Shift_JIS character that looks like a letter, a needle across two UTF-16
//! characters that were cut at an odd offset). The caller decodes the line around a find and
//! asks the real matcher.

/// The bytes a text has in an encoding. See the module documentation.
///
/// The search is linear in the bytes it looks at, whatever they are: it looks for the rarest
/// byte of the needle and compares the rest around each find, and when those comparisons pass a
/// few times the length of the bytes (a needle of 1000 `e` and a `t` in a file of `e`), it goes
/// over the bytes again with the Knuth-Morris-Pratt search, which compares each byte once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteNeedle {
    /// For each position the byte, and the byte that is the same when the case is ignored (the
    /// same value when there is none).
    classes: Vec<[u8; 2]>,
    /// The position that is looked for first: the one whose byte is the least common in text.
    anchor: usize,
    /// Whether the case of ASCII letters is ignored (a class has two bytes).
    fold: bool,
    /// The needle as the linear search compares it: each byte, in lower case when `fold`.
    norm: Vec<u8>,
    /// KMP: for each prefix of `norm`, the length of its longest proper border.
    border: Vec<usize>,
}

/// How many comparisons the quick search may make for each byte it looks at, before the linear
/// search takes over.
const QUICK_WORK_PER_BYTE: usize = 8;

impl ByteNeedle {
    /// A needle of `classes`, or `None` when it is empty.
    pub(crate) fn new(classes: Vec<[u8; 2]>) -> Option<Self> {
        if classes.is_empty() {
            return None;
        }
        let anchor = (0..classes.len())
            .max_by_key(|&i| (rarity(classes[i][0]).min(rarity(classes[i][1])), i))
            .unwrap_or(0);
        let fold = classes.iter().any(|c| c[0] != c[1]);
        let norm: Vec<u8> = classes
            .iter()
            .map(|c| {
                if fold {
                    c[0].to_ascii_lowercase()
                } else {
                    c[0]
                }
            })
            .collect();
        let mut border = vec![0; norm.len()];
        let mut k = 0;
        for i in 1..norm.len() {
            while k > 0 && norm[i] != norm[k] {
                k = border[k - 1];
            }
            if norm[i] == norm[k] {
                k += 1;
            }
            border[i] = k;
        }
        Some(Self {
            classes,
            anchor,
            fold,
            norm,
            border,
        })
    }

    /// The number of bytes of the needle.
    pub fn len(&self) -> usize {
        self.classes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }

    /// The offset of the first place in `bytes` where the needle is, or `None`.
    pub fn find(&self, bytes: &[u8]) -> Option<usize> {
        self.find_counting(bytes).0
    }

    /// Like [`find`](Self::find), and the number of byte comparisons it made (for a test of the
    /// work of a search).
    pub(crate) fn find_counting(&self, bytes: &[u8]) -> (Option<usize>, usize) {
        let n = self.classes.len();
        if bytes.len() < n {
            return (None, 0);
        }
        let budget = QUICK_WORK_PER_BYTE * bytes.len() + 64;
        let [a, b] = self.classes[self.anchor];
        // The anchor of a needle at `at` is at `at + anchor`: look for the anchor byte in the
        // bytes where an anchor of a whole needle can be.
        let last = bytes.len() - n + self.anchor;
        let mut from = self.anchor;
        let mut work = 0;
        while from <= last {
            let Some(skip) = position_of(&bytes[from..=last], a, b) else {
                return (None, work);
            };
            let hit = from + skip;
            let at = hit - self.anchor;
            let (matched, compared) = self.matches_at(bytes, at);
            work += compared + 1;
            if matched {
                return (Some(at), work);
            }
            if work > budget {
                let (found, linear) = self.find_linear(bytes);
                return (found, work + linear);
            }
            from = hit + 1;
        }
        (None, work)
    }

    /// Compares the needle with the bytes at `at`: whether it is there, and how many bytes were
    /// compared.
    fn matches_at(&self, bytes: &[u8], at: usize) -> (bool, usize) {
        let mut compared = 0;
        for (c, &x) in self.classes.iter().zip(&bytes[at..]) {
            compared += 1;
            if x != c[0] && x != c[1] {
                return (false, compared);
            }
        }
        (true, compared)
    }

    /// Knuth-Morris-Pratt: each byte of `bytes` is compared a bounded number of times.
    fn find_linear(&self, bytes: &[u8]) -> (Option<usize>, usize) {
        let n = self.norm.len();
        let (mut k, mut work) = (0, 0);
        for (i, &x) in bytes.iter().enumerate() {
            let x = if self.fold { x.to_ascii_lowercase() } else { x };
            while k > 0 && x != self.norm[k] {
                k = self.border[k - 1];
                work += 1;
            }
            work += 1;
            if x == self.norm[k] {
                k += 1;
            }
            if k == n {
                return (Some(i + 1 - n), work);
            }
        }
        (None, work)
    }
}

/// How rare a byte is in text: a bigger number is rarer.
fn rarity(b: u8) -> u8 {
    match b {
        b' ' | 0 => 0,
        b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'r' | b'h' | b'l' | b'E' | b'T'
        | b'A' | b'O' | b'I' | b'N' | b'S' | b'R' | b'H' | b'L' => 1,
        b'a'..=b'z' | b'A'..=b'Z' => 2,
        0x80..=0xFF => 3,
        _ => 4,
    }
}

const LOW: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

/// Whether some byte of `v` is zero (it may also say so for a byte next to a zero one: the
/// caller looks at the bytes).
fn has_zero(v: u64) -> bool {
    v.wrapping_sub(LOW) & !v & HIGH != 0
}

/// The offset of the first byte of `bytes` that is `a` or `b`, eight bytes at a time.
fn position_of(bytes: &[u8], a: u8, b: u8) -> Option<usize> {
    let (ra, rb) = (u64::from(a) * LOW, u64::from(b) * LOW);
    let (words, rest) = bytes.as_chunks::<8>();
    for (n, chunk) in words.iter().enumerate() {
        let word = u64::from_le_bytes(*chunk);
        if (has_zero(word ^ ra) || (a != b && has_zero(word ^ rb)))
            && let Some(i) = chunk.iter().position(|&x| x == a || x == b)
        {
            return Some(n * 8 + i);
        }
    }
    rest.iter()
        .position(|&x| x == a || x == b)
        .map(|i| words.len() * 8 + i)
}

impl super::Encoding {
    /// The bytes that the text `text` takes in this encoding, for [`ByteNeedle::find`] to look
    /// for in the bytes of a file before they are decoded. With `fold_ascii_case` the ASCII
    /// letters of the text match in both cases (as a search that ignores case does, which is
    /// done by `fold_char`).
    ///
    /// `None` when the bytes of a match cannot be told from the text alone, so that a caller
    /// must decode everything: an encoding that keeps a state (ISO-2022-JP, UTF-7), one in
    /// which a letter is not the byte of the same value (UTF-32, CESU-8, EBCDIC code pages), a
    /// text that is not ASCII in an encoding other than UTF-8 and UTF-16, a char that is the
    /// stand-in of an invalid byte, an empty text, a folded text that has a char other than
    /// ASCII, and a folded text with a K (the Kelvin sign U+212A folds to k, and is no ASCII).
    ///
    /// A find is wrong only one way: bytes may be found that are no match (the trail byte of a
    /// Shift_JIS character that looks like a letter; a UTF-16 needle at an odd offset), and the
    /// caller decodes the line and asks the matcher. If the text is in a line of the decoded
    /// file, its bytes are in the bytes of that line.
    pub fn byte_needle(self, text: &str, fold_ascii_case: bool) -> Option<ByteNeedle> {
        use super::{Encoding, INVALID_BYTE_BASE};
        if text.is_empty() || text.chars().any(|c| u32::from(c) >= INVALID_BYTE_BASE) {
            return None;
        }
        if fold_ascii_case
            && !text
                .chars()
                .all(|c| c.is_ascii() && !matches!(c, 'k' | 'K'))
        {
            return None;
        }
        let class = |b: u8| {
            if fold_ascii_case {
                [b.to_ascii_lowercase(), b.to_ascii_uppercase()]
            } else {
                [b, b]
            }
        };
        match self {
            Encoding::Utf8 => ByteNeedle::new(text.bytes().map(class).collect()),
            Encoding::Utf16Le | Encoding::Utf16Be => {
                let big = self == Encoding::Utf16Be;
                let mut classes = Vec::new();
                for unit in text.encode_utf16() {
                    let [lo, hi] = unit.to_le_bytes();
                    let (first, second) = if big { (hi, lo) } else { (lo, hi) };
                    // A folded text is ASCII: one of the two bytes is a letter or another ASCII
                    // char, the other is 0, which has no other case.
                    classes.push(class(first));
                    classes.push(class(second));
                }
                ByteNeedle::new(classes)
            }
            Encoding::ShiftJis | Encoding::EucJp | Encoding::Latin1 | Encoding::CodePage(_) => {
                let codec = self.codec();
                if !text.is_ascii() || !codec.is_stateless() || !is_ascii_transparent(codec) {
                    return None;
                }
                ByteNeedle::new(text.bytes().map(class).collect())
            }
            _ => None,
        }
    }
}

/// Whether every ASCII byte, alone, decodes to the ASCII char of the same value.
fn is_ascii_transparent(codec: &dyn super::Codec) -> bool {
    let mut out = String::new();
    (0u8..0x80).all(|b| {
        out.clear();
        codec.decode(&[b], &mut out);
        out.len() == 1 && out.as_bytes()[0] == b
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(text: &str) -> ByteNeedle {
        ByteNeedle::new(text.bytes().map(|b| [b, b]).collect()).unwrap()
    }

    fn folded(text: &str) -> ByteNeedle {
        ByteNeedle::new(
            text.bytes()
                .map(|b| [b.to_ascii_lowercase(), b.to_ascii_uppercase()])
                .collect(),
        )
        .unwrap()
    }

    /// The simple way: try every offset.
    fn reference(needle: &ByteNeedle, bytes: &[u8]) -> Option<usize> {
        let n = needle.len();
        (0..=bytes.len().checked_sub(n)?).find(|&at| needle.matches_at(bytes, at).0)
    }

    #[test]
    fn finds_what_a_try_of_every_offset_finds() {
        let text =
            b"the quick brown fox jumps over the lazy dog, THE END; \xE3\x81\x82\xE3\x81\x84 xx";
        for needle in [
            "the",
            "fox",
            "THE",
            "end",
            "lazy dog",
            "xx",
            "x",
            "zz",
            "dog,",
            "\u{3042}\u{3044}",
            "over the lazy dog, THE END; ",
        ] {
            for n in [exact(needle), folded(needle)] {
                for len in 0..=text.len() {
                    for from in [0, 1, 3, 7] {
                        if from > len {
                            continue;
                        }
                        let slice = &text[from..len];
                        assert_eq!(
                            n.find(slice),
                            reference(&n, slice),
                            "{needle:?} in {from}..{len}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_needle_longer_than_the_bytes_is_not_found() {
        assert_eq!(exact("abc").find(b"ab"), None);
        assert_eq!(exact("abc").find(b""), None);
        assert_eq!(exact("abc").find(b"abc"), Some(0));
    }

    #[test]
    fn the_case_is_ignored_for_a_folded_needle_only() {
        assert_eq!(folded("Fox").find(b"a fOX"), Some(2));
        assert_eq!(exact("Fox").find(b"a fOX"), None);
    }

    /// The comparisons are a few times the bytes, whatever the bytes are (the quick search
    /// compares about a thousand bytes at each of a million finds here), and the answer is the
    /// one of the simple search.
    #[test]
    fn the_work_is_linear_in_the_bytes_for_the_worst_cases() {
        use crate::encoding::Encoding;
        let run = "e".repeat(1000);
        let text = format!("{run}tx");
        let mut cases: Vec<(String, ByteNeedle, Vec<u8>)> = Vec::new();
        for enc in [
            Encoding::Utf8,
            Encoding::ShiftJis,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
        ] {
            for fold in [false, true] {
                let needle = enc.byte_needle(&text, fold).unwrap();
                for (what, hay) in [
                    ("a run of e", "e".repeat(1 << 20)),
                    ("a run of E", "E".repeat(1 << 20)),
                    (
                        "the run and the end",
                        format!("{}{}", "e".repeat(1 << 20), "tx"),
                    ),
                ] {
                    let mut bytes = Vec::new();
                    enc.codec().encode(&hay, &mut bytes).unwrap();
                    cases.push((format!("{enc:?} fold {fold} {what}"), needle.clone(), bytes));
                }
            }
        }
        for (what, needle, bytes) in cases {
            let (found, work) = needle.find_counting(&bytes);
            assert!(
                work <= 20 * bytes.len(),
                "{what}: {work} comparisons for {} bytes",
                bytes.len()
            );
            // The run and the end holds the needle (in the case of the needle, or folded).
            if what.ends_with("the run and the end") {
                assert!(found.is_some(), "{what}");
            } else {
                assert!(found.is_none(), "{what}");
            }
        }
    }

    #[test]
    fn the_linear_search_finds_what_the_quick_search_finds() {
        let needle = ByteNeedle::new(
            "eeeeeeeet"
                .bytes()
                .map(|b| [b.to_ascii_lowercase(), b.to_ascii_uppercase()])
                .collect(),
        )
        .unwrap();
        for text in [
            "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeet",
            "eeeEEEEEEEEeeeeeEEeeeEeEeeeEEeeET",
            "tEEEEEEEEtEEEEEEEEEeeeeeeeeeeeeee",
            "eeeeeeee",
            "",
        ] {
            let bytes = text.as_bytes();
            assert_eq!(
                needle.find_linear(bytes).0,
                reference(&needle, bytes),
                "{text}"
            );
            assert_eq!(needle.find(bytes), reference(&needle, bytes), "{text}");
        }
    }

    #[test]
    fn an_empty_needle_is_none() {
        assert!(ByteNeedle::new(Vec::new()).is_none());
    }
}

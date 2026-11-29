// Derived from Sakura Editor (zlib License):
//   sakura_core/charset/charcode.cpp (CCharWidthCache::Init, QueryPixelWidth, CalcPxWidthByFont,
//     WCODE::IsControlCode)
// Modified: rewritten in Rust. The measuring itself (`GetTextExtentPoint32W`) is a function the
// caller gives; what is kept here is what Sakura does with the numbers it gets back.
//
// Copyright (C) 2018-2022, Sakura Editor Organization
//
// zlib License
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
//
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
//
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.

//! The widths of characters in the print fonts (ADR-0034, stage 6).
//!
//! Sakura measures every character with the print font and puts it where the summed widths say
//! (`CCharWidthCache`, `CTextMetrics::GenerateDxArray`), for the layout and for the drawing. A
//! [`CharMeasure`] is that measuring for the layout of `matsu-print`: with one, the layout is a
//! [`matsu_layout::WidthTable`] in the unit of 0.1 mm, and without one it is the grid of cells
//! (every character one or two `print_font_width`), which is what a monospaced print font gives.

use std::fmt;
use std::sync::Arc;

use matsu_layout::X;

use crate::page::FontKind;

/// The width of a character in a print font, in 0.1 mm (the unit of `print_font_width`), given
/// the font it is in. Cheap to clone: the layout keeps one, and every clone measures the same way.
#[derive(Clone)]
pub struct CharMeasure(Arc<dyn Fn(char, FontKind) -> X + Send + Sync>);

impl CharMeasure {
    /// A measure from a function that gives the final width of a character. `kind` is
    /// [`FontKind::Han`] for ASCII and [`FontKind::Zen`] for the rest ([`font_kind_of`]).
    pub fn new(measure: impl Fn(char, FontKind) -> X + Send + Sync + 'static) -> Self {
        Self(Arc::new(measure))
    }

    /// Sakura's measure ([`FontFacts::query_width`]) over `raw`, the advance of a character in
    /// the font of its kind as the OS measures it (`GetTextExtentPoint32W`), in 0.1 mm.
    pub fn sakura(
        facts: FontFacts,
        raw: impl Fn(char, FontKind) -> u32 + Send + Sync + 'static,
    ) -> Self {
        Self::new(move |c, kind| X::from_raw(facts.query_width(c, kind, &raw)))
    }

    /// The width of `c` in the font of `kind`.
    pub fn width(&self, c: char, kind: FontKind) -> X {
        (self.0)(c, kind)
    }
}

impl fmt::Debug for CharMeasure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CharMeasure")
    }
}

/// Two measures are equal when they are the same one (clones of each other): a function cannot be
/// compared, and a layout is made again whenever the print font changes.
impl PartialEq for CharMeasure {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for CharMeasure {}

/// What `CCharWidthCache` knows of the print fonts besides the advance of each character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontFacts {
    /// The width of a half-width character (`m_han_size.cx`), the larger of the two print
    /// fonts': see [`half_width_of_letters`].
    pub half_width: u32,
    /// Whether the half-width print font has a fixed pitch. Then a character wider than a
    /// half-width is made two half-widths wide.
    pub fixed_pitch: bool,
}

/// The half-width of a font from the advance of the 52 letters `A-Za-z` together
/// (`CCharWidthCache::Init`: `(cx / 26 + 1) / 2`, that is half of `cx / 26` rounded up, "tmAveCharWidth is not exact"), at least 1.
pub fn half_width_of_letters(advance_of_52_letters: u32) -> u32 {
    (advance_of_52_letters / 26).div_ceil(2).max(1)
}

impl FontFacts {
    /// `QueryPixelWidth`: the width of `c` from the advance `raw` gives.
    ///
    /// - A control character is as wide as its stand-in (a space for NUL, `･` for the others) when
    ///   that is wider ("NUL is 1 px wide", 2014.12.21).
    /// - A fixed-pitch font makes a character wider than a half-width two half-widths wide: the
    ///   advance of a full-width character is not always exactly twice that of a half-width.
    /// - At least 1.
    pub fn query_width(
        &self,
        c: char,
        kind: FontKind,
        raw: &impl Fn(char, FontKind) -> u32,
    ) -> u32 {
        if is_control_code(c) {
            let own = raw(c, kind);
            let proxy = if c == '\0' { ' ' } else { '\u{ff65}' };
            return own.max(raw(proxy, font_kind_of(proxy)));
        }
        let width = raw(c, kind);
        if self.fixed_pitch && self.half_width < width {
            return 2 * self.half_width;
        }
        width.max(1)
    }
}

/// `WCODE::IsControlCode`: the C0 controls except tab, line feed and carriage return, and DEL.
fn is_control_code(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}')
}

/// The print font of a character, as `WCODE::GetFontNo` (0x0080..=0xFFFF in UTF-16, so every
/// character that is not ASCII): half-width for ASCII, full-width for the rest.
pub fn font_kind_of(c: char) -> FontKind {
    if c.is_ascii() {
        FontKind::Han
    } else {
        FontKind::Zen
    }
}

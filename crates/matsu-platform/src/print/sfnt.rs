//! Measuring a print font from its file (ADR-0034, stage 6, part 2): what the PDF writer and
//! Linux use, where there is no GDI and no Core Text. The font is the file that krilla embeds
//! ([`super::pdf`]), so that what is measured is what is drawn. krilla neither shapes the text
//! nor falls back to other fonts: a character is its glyph's advance in `hmtx`, and a character
//! that the font lacks is glyph 0, the font's empty glyph (ADR-0011), whose advance counts.
//!
//! The size is the one Windows draws (see `gdi_measure`): the height of the setting is the
//! height of a cell, as Sakura's positive `lfHeight`, and the em is smaller by the internal
//! leading. GDI's cell is `usWinAscent + usWinDescent` of the `OS/2` table (the `hhea` ascent and
//! descent when the font has no `OS/2`), so the em of a cell `height` high is
//! `height * units_per_em / (usWinAscent + usWinDescent)`.

use std::sync::Arc;

use matsu_print::{CharMeasure, FontFacts, FontKind, PrintSetting, half_width_of_letters};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};

/// The 52 letters Sakura measures for the half-width of a font.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// A font file (or one face of a collection) that has been checked to be readable.
#[derive(Clone)]
pub struct Sfnt {
    #[expect(
        clippy::rc_buffer,
        reason = "krilla takes the font data as an `Arc<Vec<u8>>`, so the file is shared with it and not copied"
    )]
    data: Arc<Vec<u8>>,
    index: u32,
    units_per_em: u32,
    /// The height of a cell in font units: GDI's `tmHeight`.
    cell: u32,
    /// The `isFixedPitch` of the `post` table.
    fixed_pitch: bool,
}

impl Sfnt {
    /// The face `index` of the font file `data`, or `None` when it cannot be read or has no
    /// usable size.
    #[expect(
        clippy::rc_buffer,
        reason = "krilla takes the font data as an `Arc<Vec<u8>>`, so the file is shared with it and not copied"
    )]
    pub fn new(data: Arc<Vec<u8>>, index: u32) -> Option<Self> {
        let font = FontRef::from_index(&data, index).ok()?;
        let units_per_em = u32::from(font.head().ok()?.units_per_em());
        let win = font
            .os2()
            .ok()
            .map(|os2| u32::from(os2.us_win_ascent()) + u32::from(os2.us_win_descent()))
            .filter(|&cell| cell > 0);
        let cell = win.or_else(|| {
            let hhea = font.hhea().ok()?;
            let cell = i32::from(hhea.ascender().to_i16()) - i32::from(hhea.descender().to_i16());
            u32::try_from(cell).ok().filter(|&cell| cell > 0)
        })?;
        let fixed_pitch = font.post().is_ok_and(|post| post.is_fixed_pitch() != 0);
        (units_per_em > 0).then_some(Self {
            data,
            index,
            units_per_em,
            cell,
            fixed_pitch,
        })
    }

    fn font(&self) -> Option<FontRef<'_>> {
        FontRef::from_index(&self.data, self.index).ok()
    }

    /// The advance of `c` in font units: that of the glyph the font has for it, or of glyph 0
    /// (the empty glyph the PDF prints for a character the font lacks).
    pub fn advance_units(&self, c: char) -> u32 {
        let Some(font) = self.font() else {
            return 0;
        };
        let glyph = font.charmap().map(c).unwrap_or_default();
        font.glyph_metrics(
            skrifa::instance::Size::unscaled(),
            skrifa::instance::LocationRef::default(),
        )
        .advance_width(glyph)
        .map_or(0, |advance| advance.round().max(0.0) as u32)
    }

    /// The em, in 0.1 mm, of this font made for a cell `height` (0.1 mm) high.
    pub fn em(&self, height: i32) -> f32 {
        height as f32 * self.units_per_em as f32 / self.cell as f32
    }

    /// `units` font units in 0.1 mm, for a cell `height` high; rounded to a whole 0.1 mm as GDI
    /// gives whole pixels.
    fn scaled(&self, units: u64, height: i32) -> u32 {
        let cell = u64::from(self.cell);
        let height = u64::try_from(height).unwrap_or(0);
        ((units * height + cell / 2) / cell) as u32
    }

    /// The advance of `c` in 0.1 mm, in the font made for a cell `height` high.
    pub fn advance(&self, c: char, height: i32) -> u32 {
        self.scaled(u64::from(self.advance_units(c)), height)
    }

    /// The width of `text` in 0.1 mm, in this font at an em of `em` (0.1 mm): the advances
    /// added up, as krilla places the glyphs. Not rounded per character.
    pub fn text_width(&self, text: &str, em: i32) -> i32 {
        let units: u64 = text.chars().map(|c| u64::from(self.advance_units(c))).sum();
        let em = u64::try_from(em).unwrap_or(0);
        let upem = u64::from(self.units_per_em);
        i32::try_from((units * em + upem / 2) / upem).unwrap_or(i32::MAX)
    }
}

/// The measure of the print fonts of `setting` in the files `han` and `zen` (the same font for
/// both when they are the same family), as Sakura measures them (`CCharWidthCache`): the
/// advances in 0.1 mm of fonts made for cells `print_font_height` high.
pub fn measure_of(setting: &PrintSetting, han: Sfnt, zen: Sfnt) -> CharMeasure {
    let height = setting.print_font_height;
    let letters = |font: &Sfnt| {
        let units: u64 = LETTERS
            .chars()
            .map(|c| u64::from(font.advance_units(c)))
            .sum();
        half_width_of_letters(font.scaled(units, height))
    };
    let facts = FontFacts {
        half_width: letters(&han).max(letters(&zen)),
        fixed_pitch: han.fixed_pitch,
    };
    CharMeasure::sakura(facts, move |c, kind| match kind {
        FontKind::Zen => zen.advance(c, height),
        _ => han.advance(c, height),
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A font made in memory, with the tables the measuring reads (`head`, `hhea`, `maxp`,
    /// `hmtx`, `cmap`, `OS/2`, `post`) and no outlines: a few characters with their advances and
    /// glyph 0, which the missing characters get. 1000 units to the em.
    ///
    /// The proportional one (`mono` false) has a cell of 1200 (an internal leading of 200, like
    /// Arial's): `i` 250, `W` 950, `m` 800, a blank 300, a full-width `あ` 1000 and the empty
    /// glyph 500. The monospaced one has a cell of 1000, as ＭＳ 明朝: half-widths 500 and 1000
    /// for `あ`, and the `post` flag of a fixed pitch.
    pub fn test_font(mono: bool) -> Sfnt {
        let mut chars: Vec<(char, u16)> = if mono {
            vec![('i', 500), ('W', 500), ('m', 500), (' ', 500), ('あ', 1000)]
        } else {
            vec![('i', 250), ('W', 950), ('m', 800), (' ', 300), ('あ', 1000)]
        };
        // What the default header and footer and the sample texts of the tests are made of.
        chars.extend("x()-1".chars().map(|c| (c, if mono { 500 } else { 600 })));
        chars.extend("日本語無題".chars().map(|c| (c, 1000)));
        let be16 = |v: u16| v.to_be_bytes().to_vec();
        let be32 = |v: u32| v.to_be_bytes().to_vec();
        let cat = |parts: &[Vec<u8>]| parts.concat();
        let glyphs = 1 + chars.len() as u16;
        // Glyph 0 is the empty glyph.
        let mut advances = vec![500u16];
        advances.extend(chars.iter().map(|&(_, a)| a));

        let head = cat(&[
            be32(0x0001_0000),
            be32(0),
            be32(0),
            be32(0x5F0F_3CF5),
            be16(0),
            be16(1000), // unitsPerEm
            vec![0; 16],
            be16(0),
            be16(0),
            be16(1000),
            be16(1000),
            be16(0),
            be16(8),
            be16(2),
            be16(0),
            be16(0),
        ]);
        let hhea = cat(&[
            be32(0x0001_0000),
            be16(900),
            be16(0xFF38), // -200
            be16(0),
            be16(1000),
            vec![0; 22],
            be16(glyphs), // numberOfHMetrics
        ]);
        let maxp = cat(&[be32(0x0000_5000), be16(glyphs)]);
        let hmtx = advances
            .iter()
            .flat_map(|&a| cat(&[be16(a), be16(0)]))
            .collect::<Vec<u8>>();
        // cmap, format 4, one segment per character, then the end segment.
        let mut sorted = chars.clone();
        sorted.sort_by_key(|&(c, _)| c);
        let seg = sorted.len() as u16 + 1;
        let mut ends = Vec::new();
        let mut starts = Vec::new();
        let mut deltas = Vec::new();
        for &(c, _) in &sorted {
            let code = c as u32 as u16;
            // The glyph of `c` is its place in `chars` + 1.
            let glyph = chars.iter().position(|&(d, _)| d == c).unwrap() as u16 + 1;
            ends.extend(be16(code));
            starts.extend(be16(code));
            deltas.extend(be16(glyph.wrapping_sub(code)));
        }
        ends.extend(be16(0xFFFF));
        starts.extend(be16(0xFFFF));
        deltas.extend(be16(1));
        let sub = cat(&[
            be16(4),
            be16(16 + 8 * seg),
            be16(0),
            be16(seg * 2),
            be16(0),
            be16(0),
            be16(0),
            ends,
            be16(0),
            starts,
            deltas,
            vec![0; 2 * seg as usize],
        ]);
        let cmap = cat(&[be16(0), be16(1), be16(3), be16(1), be32(12), sub]);
        let mut os2 = vec![0u8; 78];
        let (win_ascent, win_descent) = if mono { (800, 200) } else { (1000, 200) };
        os2[74..76].copy_from_slice(&be16(win_ascent));
        os2[76..78].copy_from_slice(&be16(win_descent));
        let mut post = vec![0u8; 32];
        post[0..4].copy_from_slice(&be32(0x0003_0000));
        post[12..16].copy_from_slice(&be32(u32::from(mono)));

        let tables: [(&[u8; 4], Vec<u8>); 7] = [
            (b"OS/2", os2),
            (b"cmap", cmap),
            (b"head", head),
            (b"hhea", hhea),
            (b"hmtx", hmtx),
            (b"maxp", maxp),
            (b"post", post),
        ];
        let mut out = cat(&[
            be32(0x0001_0000),
            be16(tables.len() as u16),
            be16(0),
            be16(0),
            be16(0),
        ]);
        let mut offset = 12 + 16 * tables.len();
        let mut body = Vec::new();
        for (tag, data) in &tables {
            out.extend(tag.iter());
            out.extend(be32(0));
            out.extend(be32(offset as u32));
            out.extend(be32(data.len() as u32));
            let mut padded = data.clone();
            while padded.len() % 4 != 0 {
                padded.push(0);
            }
            offset += padded.len();
            body.extend(padded);
        }
        out.extend(body);
        Sfnt::new(Arc::new(out), 0).expect("the test font is readable")
    }

    #[test]
    fn the_test_font_is_read() {
        let font = test_font(false);
        assert_eq!((font.units_per_em, font.cell), (1000, 1200));
        assert!(!font.fixed_pitch);
        assert!(test_font(true).fixed_pitch);
        assert_eq!(font.advance_units('i'), 250);
        assert_eq!(font.advance_units('W'), 950);
        assert_eq!(font.advance_units('あ'), 1000);
    }

    /// A character that the font lacks has the advance of glyph 0, the empty glyph that the PDF
    /// prints for it.
    #[test]
    fn a_missing_character_has_the_advance_of_the_empty_glyph() {
        let font = test_font(false);
        assert_eq!(font.advance_units('z'), 500);
        assert_eq!(font.advance_units('\u{1F600}'), 500);
    }

    /// The font is made for a cell as high as the setting says, so the em is smaller by the
    /// internal leading, and the advances are in 0.1 mm at that size.
    #[test]
    fn the_advances_are_those_of_a_font_made_for_the_cell() {
        let font = test_font(false);
        // A cell of 24 (2.4 mm) of 1200 units: 1000 units are 20 (the em), so `i` is 5.
        assert_eq!(font.em(24), 20.0);
        assert_eq!(font.advance('i', 24), 5);
        assert_eq!(font.advance('W', 24), 19);
        assert_eq!(font.advance('あ', 24), 20);
        assert_eq!(font.advance('z', 24), 10);
        // The width of a whole text at an em: the advances added up.
        assert_eq!(font.text_width("Wi", 20), 24);
        assert_eq!(font.text_width("", 20), 0);
    }

    fn setting(height: i32) -> PrintSetting {
        PrintSetting {
            print_font_height: height,
            ..PrintSetting::default()
        }
    }

    #[test]
    fn narrow_and_wide_characters_have_their_own_widths() {
        let measure = measure_of(&setting(24), test_font(false), test_font(false));
        let width = |c| measure.width(c, matsu_print::font_kind_of(c)).raw();
        assert_eq!((width('i'), width('W'), width('m')), (5, 19, 16));
        assert_eq!(width('あ'), 20);
        // Not a fixed pitch: a wide character is not made two half-widths wide.
        assert_eq!(width('z'), 10);
    }

    fn layout_of(lines: &[String], measure: Option<&CharMeasure>) -> matsu_print::Layout {
        matsu_print::Layout::new_with_measure(
            lines,
            &PrintSetting::default(),
            matsu_print::Paper::A4,
            &matsu_print::TypeOptions::default(),
            measure,
            &matsu_print::LayoutControl::default(),
        )
        .unwrap()
    }

    /// How many characters of the first line of `text` the first row of the body holds.
    fn first_row(measure: Option<&CharMeasure>, text: &str) -> usize {
        let lines = [text.to_owned(), String::new()];
        let layout = layout_of(&lines, measure);
        let page = layout
            .page(0, &lines[..], &matsu_print::HeaderContext::default())
            .unwrap();
        // The header is "(無題)": the body is the text made of the character of `text`.
        let first = text.chars().next().unwrap();
        page.texts
            .iter()
            .find(|t| t.font != FontKind::Header && t.text.starts_with(first))
            .map_or(0, |t| t.text.chars().count())
    }

    /// 150 `W`s wrap where the summed widths reach the width of the line, as Sakura's do (about 87
    /// with Arial): not at the number of cells.
    #[test]
    fn a_line_of_ws_wraps_by_the_summed_widths() {
        let measure = measure_of(&setting(24), test_font(false), test_font(false));
        let grid = first_row(None, &"W".repeat(150));
        let wrapped = first_row(Some(&measure), &"W".repeat(150));
        // The line holds `grid` cells of 12 (0.1 mm); a `W` is 19.
        let line = grid as i32 * 12;
        assert_eq!(wrapped as i32, line / 19, "grid {grid}");
        assert!(wrapped < grid);
        // The narrow `i` fits more than the grid has cells.
        let narrow = first_row(Some(&measure), &"i".repeat(800));
        assert_eq!(narrow as i32, line / 5);
        assert!(narrow > grid);
    }

    #[test]
    fn full_width_text_wraps_by_its_own_width() {
        let measure = measure_of(&setting(24), test_font(false), test_font(false));
        let grid = first_row(None, &"あ".repeat(150));
        let wrapped = first_row(Some(&measure), &"あ".repeat(150));
        // A grid takes 24 for a full-width character, the font 20.
        assert_eq!(wrapped, grid * 24 / 20);
    }

    /// A monospaced print font puts every character where the grid does: the layout and the
    /// places of the characters are the same with and without the measure.
    #[test]
    fn a_monospaced_font_keeps_the_grid() {
        let measure = measure_of(&setting(24), test_font(true), test_font(true));
        let lines = ["Wi mあ日本語 \t x".repeat(40), String::new()];
        let (grid, measured) = (layout_of(&lines, None), layout_of(&lines, Some(&measure)));
        assert_eq!(grid.page_count(), measured.page_count());
        for index in 0..grid.page_count() {
            let places = |layout: &matsu_print::Layout| {
                let page = layout
                    .page(index, &lines[..], &matsu_print::HeaderContext::default())
                    .unwrap();
                super::super::draw::page_ops(layout, &page)
            };
            assert_eq!(places(&grid), places(&measured), "page {index}");
        }
    }
}

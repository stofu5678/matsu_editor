//! The element that paints the rows in view: line numbers, selection, text, Sakura's marks, the
//! caret, the IME underline and the scroll bar. It shapes only the rows on the screen.
//!
//! Every position comes from the layout in `X` and is turned into pixels with the width of a
//! half-width character (`XScale`), so the caret and the selection stay on the grid whatever the
//! font does.
//! Sakura draws the marks that this paints in `sakura_core/view/figures/` (`CFigure_Tab.cpp`,
//! `CFigure_ZenSpace.cpp`, `CFigure_Eol.cpp`).
//!
//! The text is cut into pieces of one color (comments, strings, numbers, keywords, the matches of
//! the search; see `syntax.rs` for the rules, `matsu-coloring` for the strategies), and each piece is
//! drawn with its own colors, bold and underline. Sakura's `CEditView::DrawLayoutLine` does this.
//!
//! Over and around the text it draws the ruler (`ruler.rs`), the vertical lines, the note lines,
//! the underline of the caret line and the line of the caret column (`lines.rs`), and the
//! highlight of the bracket pair (`bracket_marks.rs`).

use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign,
    TextRun, UnderlineStyle, Window, fill, point, px, relative, rgb, size,
};
use matsu_coloring::ColorState;
use matsu_commands::context::cursor_x;
use matsu_core::buffer::Eol;
use matsu_layout::{LayoutConfig, RowInfo, X};
use matsu_print::LineTerm;

use super::caret_shape::{CaretShape, caret_shape};
use super::colors::LineColorRequest;
use super::syntax::{self, Label, Style as TextStyle};
use super::{EditorView, PaintInfo, a11y_text, bracket_marks, diff_mark, lines, ruler};
use crate::geometry::{
    HSCROLL_ARROW, HSCROLLBAR_HEIGHT, HScrollbar, Metrics, SCROLLBAR_WIDTH, SPLIT_BOX, Scrollbar,
    VSCROLL_ARROW, XScale, column_width, row_height,
};
use crate::hit::selected_x;
use crate::scroll_pos::VScroll;
use crate::search::highlight::{highlight_ranges, slot_of};
use crate::settings::view_settings::{TabMark, rgb_of};
use crate::settings::{Colors, DiffColor, Marks};
use matsu_config::settings::color::ColorEntry;
use matsu_core::diff::DiffMark;

/// The caret of overwrite mode: the caret color with some transparency.
const CARET_BLOCK_ALPHA: u32 = 0x70;

/// The mark for an ideographic space: a box (`CFigure_ZenSpace.cpp`).
const FULL_WIDTH_SPACE_MARK: &str = "□";
/// The mark for a line break, by kind. Sakura draws an arrow bent to the lower left for CRLF, an
/// arrow to the left for CR, an arrow down for LF, and a straight arrow to the lower left for NEL,
/// LS and PS (`_DrawEOL` in `sakura_core/view/figures/CFigure_Eol.cpp`).
fn eol_mark(eol: Eol) -> &'static str {
    match eol {
        Eol::CrLf => "↵",
        Eol::Cr => "←",
        Eol::Lf => "↓",
        Eol::Nel | Eol::Ls | Eol::Ps => "↙",
    }
}

const EOF_MARK: &str = "[EOF]";

/// The longest text, in bytes, whose shaped line is kept: a character with its marks.
const SHAPE_CACHE_MAX_BYTES: usize = 16;

/// How many shaped lines are kept before they are dropped to start again.
const SHAPE_CACHE_LIMIT: usize = 8192;

/// The shaped lines of single characters of the font being drawn, for the text that is placed one
/// character at a time (a proportional font, or character spacing). A shaped line holds the text,
/// the font run and the color, so it is kept by the color, bold and underline, and the cache is
/// emptied when the font or its size changes. The editor holds it from frame to frame; painting
/// reads it through a shared reference, so it is behind a cell.
#[derive(Default)]
pub(crate) struct ShapeCache(std::cell::RefCell<ShapeCacheInner>);

#[derive(Default)]
struct ShapeCacheInner {
    font: Option<(gpui::Font, u32)>,
    by_style: std::collections::HashMap<
        (u32, bool, bool),
        std::collections::HashMap<Box<str>, ShapedLine>,
    >,
    len: usize,
}

impl ShapeCache {
    /// The font and size the shaped lines are for: another one empties the cache.
    fn use_font(&self, font: &gpui::Font, size: f32) {
        let mut cache = self.0.borrow_mut();
        let now = (font.clone(), size.to_bits());
        if cache.font.as_ref() != Some(&now) {
            cache.by_style.clear();
            cache.len = 0;
            cache.font = Some(now);
        }
    }

    fn get(&self, text: &str, style: (u32, bool, bool)) -> Option<ShapedLine> {
        self.0.borrow().by_style.get(&style)?.get(text).cloned()
    }

    fn put(&self, text: &str, style: (u32, bool, bool), line: ShapedLine) {
        let mut cache = self.0.borrow_mut();
        if cache.len >= SHAPE_CACHE_LIMIT {
            cache.by_style.clear();
            cache.len = 0;
        }
        cache.len += 1;
        cache
            .by_style
            .entry(style)
            .or_default()
            .insert(text.into(), line);
    }

    /// How many lines are kept (for the tests).
    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.borrow().len
    }
}

pub(super) struct EditorElement {
    editor: Entity<EditorView>,
}

impl EditorElement {
    pub(super) fn new(editor: Entity<EditorView>) -> Self {
        Self { editor }
    }
}

/// The most columns of a tab that its mark is made for. A tab in a wide field of the TSV or CSV
/// mode can be as wide as the field.
const MAX_TAB_MARK_COLUMNS: u32 = 1024;

/// How many glyphs the mark of a tab `width` wide has. On the grid a tab is whole columns. With a
/// table of widths it can end inside a column (or be narrower than one): the mark has a glyph for
/// each column it touches, at least one, and is cut at the end of the tab when it is drawn.
fn tab_mark_columns(widths: &matsu_layout::Widths, width: X) -> u32 {
    if widths.is_table() {
        widths.to_columns_ceil(width).max(1)
    } else {
        widths.to_columns(width)
    }
}

/// A long arrow over a tab wider than [`MAX_TAB_MARK_COLUMNS`]: its head is at the end.
fn wide_long_arrow(mark: &TabMark, cols: u32) -> bool {
    cols > MAX_TAB_MARK_COLUMNS && matches!(mark, TabMark::LongArrow)
}

/// A shaped piece and the place where it goes. A character of spaced text has its underline
/// apart from the glyph, over all its width, so that the underline has no gaps; a space has
/// no glyph.
struct Placed {
    x: X,
    line: Option<ShapedLine>,
    /// The width the underline covers and its color.
    underline: Option<(X, u32)>,
    /// The right edge the glyphs are cut at: the end of a tab that is narrower than its mark.
    clip: Option<X>,
}

/// Paints a piece of text: its glyphs at its place, then its underline.
fn paint_placed(
    window: &mut Window,
    cx: &mut App,
    placed: &Placed,
    x_of: &dyn Fn(X) -> Pixels,
    y: Pixels,
    lh: Pixels,
) {
    if let Some(line) = &placed.line {
        let at = point(x_of(placed.x), y);
        match placed.clip {
            Some(edge) => {
                let mask = Bounds::from_corners(at, point(x_of(edge), y + lh));
                window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                    line.paint(at, lh, TextAlign::Left, None, window, cx).ok();
                });
            }
            None => {
                line.paint(at, lh, TextAlign::Left, None, window, cx).ok();
            }
        }
    }
    if let Some((width, color)) = placed.underline {
        window.paint_quad(fill(
            Bounds::from_corners(
                point(x_of(placed.x), y + lh - px(3.)),
                point(x_of(placed.x + width), y + lh - px(2.)),
            ),
            rgb(color),
        ));
    }
}

/// How the line number area of a row shows a bookmark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GutterMark {
    None,
    /// The area has the background of the bookmark color (and the number its text color).
    Background,
    /// A vertical line two pixels wide at the left edge, in the color of the line number.
    Line,
}

/// Sakura: `CTextDrawer::DispLineNumber` (`sakura_core/view/CTextDrawer.cpp`). When the bookmark
/// color is shown, the line number is drawn in it, which needs the line numbers to be shown
/// (the area is filled by the text drawing); when it is not shown, a bookmark is the vertical
/// line, whether the line numbers are shown or not.
fn gutter_mark(bookmarked: bool, colored: bool, line_numbers: bool) -> GutterMark {
    match (bookmarked, colored, line_numbers) {
        (false, ..) | (true, true, false) => GutterMark::None,
        (true, true, true) => GutterMark::Background,
        (true, false, _) => GutterMark::Line,
    }
}

/// How the line number of a row is drawn.
///
/// Sakura: `CTextDrawer::DispLineNumber` (`sakura_core/view/CTextDrawer.cpp`). The color of a
/// bookmark (when it is shown) wins over the plain line number color. A modified line (with the
/// color 変更行 shown, and the document modified) takes the color of 変更行; when a bookmark's
/// color is used, the 変更行 text color replaces it only if the bookmark's text color is the line
/// number's own, and the same for the background and for bold. `background` is the fill of the
/// line number area of the row, if it is not the area's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GutterStyle {
    text: u32,
    background: Option<u32>,
    bold: bool,
}

/// The colors of the DIFF mark of a line, if they are shown (`CDiffLineGetter::GetDiffColor`).
fn diff_color(colors: &Colors, mark: DiffMark) -> Option<DiffColor> {
    let color = match mark {
        DiffMark::Append => colors.diff_append,
        DiffMark::Change => colors.diff_change,
        DiffMark::Delete | DiffMark::DeleteEx => colors.diff_delete,
    };
    color.shown.then_some(color)
}

/// Which entry decided the colors of a line number.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ColorSource {
    Plain,
    Modified,
    Other,
}

/// The colors are chosen in this order, the last that applies wins: the line number, a modified
/// line, a DIFF mark, a bookmark (`CTextDrawer::DispLineNumber`). A modified line passes its
/// colors on to a line that has another color of its own, where that color is the line number's
/// own (the DIFF and bookmark entries of the default colors do not differ in bold, for example).
fn gutter_style(
    colors: &Colors,
    marks: Marks,
    bookmarked: bool,
    modified: bool,
    diff: Option<DiffMark>,
    line_numbers: bool,
) -> GutterStyle {
    let modified = modified && marks.modified;
    let bookmark_colored = bookmarked && marks.bookmark;
    let mut source = ColorSource::Plain;
    let (mut text, mut back, mut bold) = (
        colors.line_number,
        colors.line_number_background,
        colors.line_number_bold,
    );
    if modified {
        (text, back, bold) = (
            colors.modified,
            colors.modified_background,
            colors.modified_bold,
        );
        source = ColorSource::Modified;
    }
    if let Some(color) = diff.and_then(|mark| diff_color(colors, mark)) {
        (text, back, bold) = (color.text, color.background, color.bold);
        source = ColorSource::Other;
    }
    if bookmark_colored {
        (text, back, bold) = (
            colors.bookmark,
            colors.bookmark_background,
            colors.bookmark_bold,
        );
        source = ColorSource::Other;
    }
    if modified && source == ColorSource::Other {
        if colors.line_number == text {
            text = colors.modified;
        }
        if colors.line_number_background == back {
            back = colors.modified_background;
        }
        if colors.line_number_bold == bold {
            bold = colors.modified_bold;
        }
    }
    GutterStyle {
        text,
        // the color is drawn with the line number, which is not there without line numbers
        background: (line_numbers && source != ColorSource::Plain).then_some(back),
        bold,
    }
}

/// What follows the line number of a row (`CTextDrawer::DispLineNumber`, 行番号区切り).
enum Term {
    /// A vertical line at the right edge of the line number area, in the color of the number.
    Line,
    /// A character after the number.
    Char(Box<ShapedLine>),
}

struct RowPaint {
    selection: Option<(X, X)>,
    /// The line number pieces and how far right of the left edge of the numbers each goes.
    numbers: Vec<(f32, ShapedLine)>,
    /// The line number separator of the row, if the type has one and the row has a layout.
    term: Option<Term>,
    /// The color of the line number (what the separator line is drawn in).
    number_color: u32,
    /// Where the note line starts in the line number area: the left edge when the area has the
    /// background of the text, else the right edge of the numbers (`DispNoteLine` from
    /// `DispLineNumber`).
    note_from: f32,
    /// The line of this row has a bookmark (every row of a wrapped line shows it, as in Sakura:
    /// `CTextDrawer::DispLineNumber` looks at the line of each layout row).
    bookmarked: bool,
    /// The fill of the line number area of this row (see [`GutterStyle`]).
    gutter_background: Option<u32>,
    /// The DIFF mark of the line and the color it is drawn in (the text color of the line number).
    diff: Option<(DiffMark, u32)>,
    /// The background of the whole row, when it is not the one of the text: the caret line and
    /// the odd rows (`CBK`, `EBK`).
    row_background: Option<u32>,
    /// The backgrounds of pieces of text that are not the text's: from and to, and color.
    backs: Vec<(X, X, u32)>,
    /// The backgrounds of the selected parts of the pieces.
    selected_backs: Vec<(X, X, u32)>,
    /// Underlines under the mark of a tab or a space, from the text around it.
    underlines: Vec<(X, X, u32)>,
    text: Vec<Placed>,
    /// The same pieces in the colors of selected text, when the row has a selection.
    selected_text: Vec<Placed>,
    marks: Vec<Placed>,
    /// The span of the IME composition on this row.
    marked: Option<(X, X)>,
}

/// A bracket of the pair drawn in the color `BRC`.
struct BracketPaint {
    /// The index in `rows`.
    row: usize,
    x: X,
    width: X,
    /// The fill under the bracket.
    back: u32,
    text: ShapedLine,
}

/// The ruler: its scale, and the numbers of the tens.
struct RulerPaint {
    height: f32,
    background: u32,
    color: u32,
    scale: ruler::Scale,
    numbers: Vec<(f32, ShapedLine)>,
    /// The mark of the caret: from x, to x, from y, to y; and its color.
    caret: Option<((f32, f32, f32, f32), u32)>,
}

/// The lines over the text, in pixels from the left of the text area.
#[derive(Default)]
struct LinesPaint {
    /// The x of the vertical lines at given columns, their color, and whether they are dotted.
    vertical: Vec<f32>,
    vertical_color: u32,
    vertical_dotted: bool,
    /// The y of a note line inside a row, and its color.
    note: Option<(f32, u32)>,
    /// The x of the line of the caret column (and the second one of a bold line), and its color.
    caret_column: Vec<f32>,
    caret_column_color: u32,
    /// The index in `rows` of the caret row, and the color of its underline.
    underline: Option<(usize, u32)>,
    /// The x of the vertical line at the wrap column (`RAP`), and its color.
    wrap: Option<(f32, u32)>,
}

pub(super) struct Prepaint {
    rows: Vec<RowPaint>,
    /// The space above the first row: the ruler and the space under it.
    top_margin: f32,
    /// The height of the ruler (0 when it is not shown), the top part of the margin.
    ruler_px: f32,
    ruler: Option<RulerPaint>,
    lines: LinesPaint,
    brackets: Vec<BracketPaint>,
    /// The index in `rows`, where and the shape of the caret (`caret_shape`).
    caret: Option<(usize, X, CaretShape)>,
    colors: Colors,
    show_line_numbers: bool,
    /// The width of the line numbers and what is right of them up to the text: the line number
    /// area without the space before the text (`CTextArea::GetLineNumberWidth`).
    number_area_width: f32,
    /// The digits of the line numbers.
    digits: usize,
    /// The bookmark color is shown (see `Marks::bookmark`).
    bookmark_colored: bool,
    cell: f32,
    /// The pixels of the layout's `X`.
    scale: XScale,
    line_height: f32,
    gutter_width: f32,
    y_offset: f32,
    /// The vertical position of this frame, made for this frame's row height: prepaint and paint
    /// both use it, so that the bar and the background image agree with the rows.
    vscroll: VScroll,
    widest: u32,
    total_rows: usize,
    /// The height of the horizontal scroll bar at the bottom: 0 when the view has none.
    hbar_height: f32,
    /// The right end of the selection in columns, for the range of the horizontal scroll bar.
    selection_edge: u32,
    /// The background image of the type, if it has one that is read and not fully transparent.
    back_image: Option<super::back_paint::BackPaint>,
}

impl IntoElement for EditorElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

/// How text is put on the layout: the pixels of `X`, and whether the columns have spacing.
struct Grid {
    scale: XScale,
    /// Every character is placed on its own: the columns have spacing (a font cannot space its
    /// glyphs), or the font is proportional and the layout gives each character its own width.
    per_char: bool,
    /// The part of a row the window shows, with a margin: characters placed one by one outside it
    /// are left out (a row can have thousands of columns).
    visible: std::ops::Range<X>,
}

/// The characters of `label` with the position each starts at and the width it covers: what
/// matsu-layout gives them, one character (a code point) at a time.
fn glyph_cells(x: X, label: &str, width_of: impl Fn(char) -> X) -> Vec<(X, char, X)> {
    let mut x = x;
    label
        .chars()
        .map(|c| {
            let width = width_of(c);
            let cell = (x, c, width);
            x += width;
            cell
        })
        .collect()
}

/// The `width` from `x` overlaps the range shown.
fn overlaps(x: X, width: X, shown: &std::ops::Range<X>) -> bool {
    x + width > shown.start && x < shown.end
}

/// The pieces `place` shapes and puts one by one: the extended grapheme clusters of `label`
/// (UAX 29, `unicode-segmentation`: marks, variation selectors, ZWJ sequences, flags, skin tones,
/// Hangul jamo, Prepend, Indic conjuncts), with the neighbors of a script that shapes its letters
/// together ([`complex_script`]) joined into one piece. Each piece has the position of its first
/// character, its bytes in the label and the width of all of them. A font draws such a piece as
/// one glyph, which shaping the characters one by one would break. Ligatures of other scripts
/// (fi) are not kept. `cells` are the characters of `label` ([`glyph_cells`]).
fn clusters(label: &str, cells: &[(X, char, X)]) -> Vec<(X, std::ops::Range<usize>, X)> {
    use unicode_segmentation::UnicodeSegmentation;
    let mut out: Vec<(X, std::ops::Range<usize>, X)> = Vec::with_capacity(cells.len());
    let mut cells = cells.iter();
    let mut after_complex = false;
    let mut after_virama = false;
    for (start, grapheme) in label.grapheme_indices(true) {
        let end = start + grapheme.len();
        let first = grapheme.chars().next().unwrap_or(' ');
        let (mut at, mut width) = (None, X::ZERO);
        // the characters of this grapheme, in the same order as in the cells
        let mut left = grapheme.len();
        while left > 0 {
            let Some(&(c_x, c, c_width)) = cells.next() else {
                break;
            };
            at.get_or_insert(c_x);
            width += c_width;
            left = left.saturating_sub(c.len_utf8());
        }
        let Some(at) = at else { break };
        let complex = complex_script(first);
        match out.last_mut() {
            Some(last) if after_virama || (after_complex && complex) => {
                last.1.end = end;
                last.2 += width;
            }
            _ => out.push((at, start..end, width)),
        }
        after_complex = complex;
        after_virama = grapheme.chars().next_back().is_some_and(is_virama);
    }
    out
}

/// A letter of a script whose letters change shape with the ones around them, or run right to
/// left (Arabic, Hebrew, Syriac, Thaana, NKo, the Indic scripts, Thai, Lao, Tibetan, Myanmar,
/// Khmer): a run of them is one cluster, so that their joins, conjuncts, reordered vowel signs
/// and direction survive. Numerals and the punctuation of these scripts are not letters of the
/// run: with spacing they are placed one by one, as the layout has them. The rule is an
/// approximation of the rule that joins letters across grapheme clusters.
fn complex_script(c: char) -> bool {
    let in_script = matches!(c as u32,
        0x0590..=0x08FF | 0x0900..=0x0DFF | 0x0E00..=0x0EFF | 0x0F00..=0x0FFF | 0x1000..=0x109F
        | 0x1780..=0x17FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF);
    let punctuation = matches!(c as u32,
        0x05BE | 0x05C0 | 0x05C3 | 0x05C6 | 0x05F3 | 0x05F4 | 0x060C | 0x061B | 0x061F
        | 0x066A..=0x066D | 0x06D4 | 0x0964 | 0x0965 | 0x0970 | 0x0E4F | 0x0E5A | 0x0E5B
        | 0x0F04..=0x0F12 | 0x104A..=0x104F | 0x17D4..=0x17DA);
    in_script && !punctuation && !c.is_numeric()
}

/// A virama (the sign that kills the vowel of an Indic consonant): the consonant after it makes
/// a conjunct with the one before. The grapheme tables join them only for the scripts that have
/// an InCB property (Devanagari and a few others), so this table keeps the rest together.
fn is_virama(c: char) -> bool {
    matches!(
        c as u32,
        0x094D
            | 0x09CD
            | 0x0A4D
            | 0x0ACD
            | 0x0B4D
            | 0x0BCD
            | 0x0C4D
            | 0x0CCD
            | 0x0D4D
            | 0x0DCA
            | 0x1039
            | 0x17D2
            | 0xA806
            | 0xA8C4
            | 0xA953
    )
}

/// A shaped piece of text goes on the layout as it is when its advance is the width the layout
/// gives it (BIZ UDGothic, MS Gothic: the full-width glyphs are twice the half-width ones).
/// A font with other proportions (a fallback font, Menlo, Meiryo) would drift off the places
/// that the caret, the line break mark and the ruler are put at.
fn fits_width(advance: f32, width: X, scale: XScale) -> bool {
    (advance - scale.px(width)).abs() < 0.5
}

/// Puts the shaped `label` (at `x`, in `style`) in `out`: as one piece when the columns have no
/// spacing, the font is monospaced and its advances fit them ([`fits_width`]), else as a piece for each
/// character (with the marks and the emoji joiners that go with it, see [`clusters`]), at its
/// own place. Sakura draws each character of a row at its own place
/// (`CTextDrawer::DispText` with the dx array), whatever the advances of the font are.
fn place(
    window: &mut Window,
    out: &mut Vec<Placed>,
    (x, label, style): (X, &str, &TextStyle),
    width_of: impl Fn(char) -> X,
    grid: &Grid,
    shape: &dyn Fn(&mut Window, &str, &TextStyle) -> ShapedLine,
) {
    let glyphs = glyph_cells(x, label, width_of);
    if !grid.per_char {
        let whole = shape(window, label, style);
        let total: X = glyphs.iter().map(|g| g.2).sum();
        if fits_width(f32::from(whole.width()), total, grid.scale) {
            out.push(Placed {
                x,
                line: Some(whole),
                underline: None,
                clip: None,
            });
            return;
        }
    }
    // Each cluster is shaped alone, so its underline would stop at the glyph: the underline is
    // a line across the columns of the cluster instead.
    let glyph_style = TextStyle {
        underline: false,
        ..*style
    };
    for (x, bytes, width) in clusters(label, &glyphs) {
        if !overlaps(x, width, &grid.visible) {
            continue;
        }
        let text = &label[bytes];
        let underline = style.underline.then_some((width, style.text));
        let blank = text.chars().all(char::is_whitespace);
        if blank {
            // A space has nothing to paint but its underline, which joins the one before it:
            // a tab in a wide field has a long run of them.
            match (underline, out.last_mut()) {
                (None, _) => continue,
                (Some(_), Some(last))
                    if last.line.is_none()
                        && last
                            .underline
                            .is_some_and(|(n, color)| last.x + n == x && color == style.text) =>
                {
                    last.underline = last.underline.map(|(n, color)| (n + width, color));
                    continue;
                }
                _ => {}
            }
        }
        out.push(Placed {
            x,
            line: (!blank).then(|| shape(window, text, &glyph_style)),
            underline,
            clip: None,
        });
    }
}

fn run(font: &gpui::Font, len: usize, color: u32) -> TextRun {
    TextRun {
        len,
        font: font.clone(),
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

/// A run for text in a style: its color, bold (`bold_font`) and underline.
/// `_DispEOF` (`view/figures/CFigure_Eol.cpp`): [EOF] in the colors of its own entry, the text and
/// the background (the text is opaque), without borrowing from the text around it.
fn eof_style(entry: &ColorEntry) -> TextStyle {
    TextStyle {
        text: rgb_of(entry.text),
        back: Some(rgb_of(entry.back)),
        bold: entry.bold,
        underline: entry.underline,
    }
}

fn styled_run(font: &gpui::Font, bold_font: &gpui::Font, len: usize, style: &TextStyle) -> TextRun {
    TextRun {
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            color: Some(rgb(style.text).into()),
            wavy: false,
        }),
        ..run(if style.bold { bold_font } else { font }, len, style.text)
    }
}

impl Element for EditorElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        let _measure = matsu_core::measure::span("ui.prepaint");
        let editor = self.editor.read(cx);
        let doc = editor.document.read(cx).doc();
        let layout = &editor.layout;
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let font = style.font();
        let settings = &editor.prefs.settings;
        // The row is the height of the font's line and the line spacing of the type, which can be
        // negative (`CTextMetrics::Update`).
        let line_height = row_height(f32::from(window.line_height()), settings.line_space);
        let colors = settings.colors;
        let rules = &settings.coloring;
        let marks_shown = settings.marks;
        let show_line_numbers = settings.show_line_numbers;

        let shape = |window: &mut Window, text: &str, color: u32| -> ShapedLine {
            let text: SharedString = text.to_owned().into();
            let runs = [run(&font, text.len(), color)];
            window
                .text_system()
                .shape_line(text, font_size, &runs, None)
        };
        let bold_font = gpui::Font {
            weight: gpui::FontWeight::BOLD,
            ..font.clone()
        };
        let shape_number = |window: &mut Window, text: &str, color: u32, bold: bool| {
            let text: SharedString = text.to_owned().into();
            let runs = [run(
                if bold { &bold_font } else { &font },
                text.len(),
                color,
            )];
            window
                .text_system()
                .shape_line(text, font_size, &runs, None)
        };

        // Characters are placed one by one with spacing or a proportional font: the same
        // characters come again and again, so each is shaped once and kept (stage 0 of ADR-0034
        // measured 1.3-2.3 ms a screen for a call to the text system for every character).
        let per_char = settings.column_space > 0 || layout.config().width.is_table();
        if per_char {
            editor.shapes.use_font(&font, f32::from(font_size));
        }
        let shape_styled = |window: &mut Window, text: &str, style: &TextStyle| -> ShapedLine {
            let cache_key = (style.text, style.bold, style.underline);
            let cacheable = per_char && text.len() <= SHAPE_CACHE_MAX_BYTES;
            if cacheable && let Some(hit) = editor.shapes.get(text, cache_key) {
                return hit;
            }
            let shared: SharedString = text.to_owned().into();
            let runs = [styled_run(&font, &bold_font, shared.len(), style)];
            let shaped = window
                .text_system()
                .shape_line(shared, font_size, &runs, None);
            if cacheable {
                editor.shapes.put(text, cache_key, shaped.clone());
            }
            shaped
        };

        // One column is the advance of a half-width character and the character spacing of the
        // type (`m_nDxBasis`). The text is placed one character at a time when there is spacing.
        let half = f32::from(shape(window, "0000000000", colors.text).width()) / 10.0;
        let half = if half > 0.0 { half } else { 8.0 };
        let cell = column_width(half, settings.column_space);
        let widths = &layout.config().width;
        let scale = XScale::new(cell, widths.per_column());
        let first_visible = scale.column_start(editor.scroll_x);
        let shown_columns = (f32::from(bounds.size.width) / cell).ceil() as u32;
        let margin = widths.to_x(4);
        let grid = &Grid {
            scale,
            per_char,
            visible: first_visible.saturating_sub(margin)
                ..first_visible + widths.to_x(shown_columns) + margin,
        };
        // What one column is in `X`, for what is one column wide in any width (the line break
        // mark, the caret of the end of a line).
        let one = widths.to_x(1);

        // The row height of this frame may differ from the one the offset was kept for.
        let vscroll = editor.vscroll.renormalized(line_height);
        let first_row = vscroll.row();
        let y_offset = -vscroll.offset();
        let top_margin = settings.top_margin() as f32;
        // The horizontal scroll bar takes the bottom of the view (`CreateScrollBar`).
        let hbar_height = if super::hscroll::shown(cx) {
            HSCROLLBAR_HEIGHT
        } else {
            0.0
        };
        let body_height = (f32::from(bounds.size.height) - top_margin - hbar_height).max(0.0);
        let count = (body_height / line_height).ceil() as usize + 1;
        let mut rows: Vec<RowInfo> = layout.rows(doc, first_row, count).unwrap_or_default();

        // `DetectWidthOfLineNumberArea_calculate`: the digits of the last number, at least
        // `nLineNumWidth`, and a blank before them. The last number counts the lines of the text,
        // or the rows of the wrapped view (the empty row after the last line ending is no line).
        // In a window on a huge file the numbers count from the start of the file, "about"
        // (`~`, one column more) while the scan has not passed the window (ADR-0020, chapter 2).
        let line_base = editor.document.read(cx).line_base();
        let before = usize::try_from(line_base.lines_before).unwrap_or(usize::MAX / 2);
        let numbers_by_line = settings.outline.line_num_is_crlf || line_base.windowed;
        let eof_row = usize::from(layout.has_eof_row());
        let last_number = if numbers_by_line {
            doc.line_count().saturating_sub(eof_row)
        } else {
            layout.row_count().saturating_sub(eof_row)
        }
        .saturating_add(before);
        let digits = lines::line_number_columns(last_number, settings.line_num_width)
            + usize::from(line_base.approx);
        // The text starts `nLineNumberRightSpace` pixels after the line numbers
        // (`CTextArea::DetectWidthOfLineNumberArea`: `nViewAlignLeftNew += GetLeftYohaku()`).
        let gutter_width = settings.line_number_right_space as f32
            + if show_line_numbers {
                cell * (digits as f32 + 1.0) + 4.0
            } else {
                4.0
            };

        let number_area_width = gutter_width - settings.line_number_right_space as f32;
        let box_area = crate::hit::BoxArea::of_cursor(layout, doc, &editor.cursor);
        let selection = editor
            .cursor
            .selection()
            .filter(|_| !editor.cursor.is_box());
        let marked = editor.marked.clone();
        let last_line = doc.line_count().saturating_sub(1);

        // The search colors: a whole-word search numbers the words of its key, and each word has
        // the next color that is shown (`CColor_Found`).
        let search = &editor.search;
        let shown_found = colors.found.len();
        let words = search.plain().filter(|_| search.options().whole_word);
        let mut found = match search
            .matcher()
            .filter(|_| search.mark() && shown_found > 0)
        {
            Some(matcher) => {
                let _measure = matsu_core::measure::span("ui.search_highlight");
                highlight_ranges(layout, doc, &rows, &**matcher, &|text| {
                    slot_of(words.and_then(|w| w.word_slot(text)), shown_found)
                })
            }
            None => Vec::new(),
        }
        .into_iter();
        let model = editor.document.read(cx).model();
        let bookmarks = model.bookmarks();
        let diff_marks = model.diff_marks();
        let mut widest = 0;
        let mut painted = Vec::with_capacity(rows.len());
        // the row of the caret; a free caret in the gap after a wrapped row is on that row
        let caret_on_screen = crate::hit::caret_row_pos(
            layout,
            doc,
            &editor.cursor,
            matsu_commands::edit_options::get().free_cursor,
        )
        .ok();
        let caret_row_index = caret_on_screen.map(|at| at.row);
        // The colors of the line the rows are in, and the state the next line starts in: lines
        // come one after the other, so the state of the first is asked for and the others follow.
        #[expect(
            clippy::rc_buffer,
            reason = "the `Vec` of `line_runs` is moved into the `Arc`, which copies nothing; a slice would copy the runs of every painted line on every frame"
        )]
        let mut line_colors: Option<(
            usize,
            std::sync::Arc<Vec<matsu_coloring::ColorRun>>,
        )> = None;
        let version = editor.document.read(cx).version();
        let mut carried: Option<(usize, ColorState)> = None;
        for (row_index, row) in rows.iter().enumerate() {
            let (start_x, end_x) = (row.start_x, row.end_x);
            // The scroll range is in columns: all of the row has to be reachable.
            widest = widest.max(widths.to_columns_ceil(end_x));
            let bookmarked = !row.is_eof_row && bookmarks.contains(row.line);
            // the empty row after the last line break is no line (Sakura has no layout for it)
            let modified = !row.is_eof_row && model.is_line_modified(row.line);
            let diff = (!row.is_eof_row)
                .then(|| diff_marks.get(row.line))
                .flatten();
            let style = gutter_style(
                &colors,
                marks_shown,
                bookmarked,
                modified,
                diff,
                show_line_numbers,
            );
            // The digits are drawn a column apart (`DispLineNumber` uses the dx array of the font
            // with the spacing), so with spacing each digit has its own piece.
            let number = (show_line_numbers && !row.is_eof_row)
                .then(|| lines::line_number(numbers_by_line, row.row, row.line, row.row_in_line))
                .flatten();
            let numbers = if let Some(number) = number {
                let text = lines::line_number_text(
                    number.saturating_add(before),
                    digits,
                    line_base.approx,
                );
                if per_char {
                    text.chars()
                        .enumerate()
                        .filter(|(_, c)| *c != ' ')
                        .map(|(i, c)| {
                            (
                                scale.columns_px(i as u32),
                                shape_number(window, &c.to_string(), style.text, style.bold),
                            )
                        })
                        .collect()
                } else {
                    vec![(0.0, shape_number(window, &text, style.text, style.bold))]
                }
            } else {
                Vec::new()
            };
            let selected = match &box_area {
                Some(area) => area.range_on(row.row),
                None => selection.and_then(|s| selected_x(layout, doc, row, s).ok().flatten()),
            };
            let row_found = found.next().unwrap_or_default();
            let row_back =
                syntax::row_background(&colors, row.row, caret_row_index == Some(row.row));

            // The runs of colors of this row: the line is scanned from its start, in the state
            // the lines before it left, as far as the last row of it on the screen.
            let mut eol_color = matsu_coloring::ColorKind::Text;
            let row_runs = if row.is_eof_row || rules.colors_nothing() {
                Vec::new()
            } else {
                if super::colors::is_colored_by_row(doc, row.line) {
                    // A line of 1 MiB or more: the rows of it on the screen are scanned as one text.
                    if line_colors.as_ref().map(|l| l.0) != Some(row.line) {
                        let same = rows[row_index..]
                            .iter()
                            .take_while(|r| r.line == row.line)
                            .count();
                        line_colors = Some((
                            row.line,
                            super::colors::colored_rows(
                                rules,
                                &rows[row_index..row_index + same],
                                || editor.color_states.state_at(doc, rules, row.line).0,
                            ),
                        ));
                    }
                } else if line_colors.as_ref().map(|l| l.0) != Some(row.line)
                    && let Ok(Some(ll)) = layout.line_layout(doc, row.line)
                {
                    let state = match carried.take() {
                        Some((line, state)) if line == row.line => state,
                        _ => editor.color_states.state_at(doc, rules, row.line).0,
                    };
                    let upto = rows[row_index..]
                        .iter()
                        .take_while(|r| r.line == row.line)
                        .map(|r| r.end.col)
                        .max()
                        .unwrap_or(0);
                    // The state of the next line is only needed if a next line is on the screen,
                    // and the states may have it already.
                    let want_next = rows[row_index..]
                        .iter()
                        .any(|r| !r.is_eof_row && r.line > row.line);
                    let next_known = (row.line < editor.color_states.known_lines())
                        .then(|| editor.color_states.state_at(doc, rules, row.line + 1).0);
                    let colored = editor.colored_line(LineColorRequest {
                        rules,
                        version,
                        line: row.line,
                        layout: &ll,
                        state: &state,
                        upto,
                        want_next,
                        next_known,
                        raw_len: super::colors::raw_len_of(doc, row.line),
                    });
                    carried = colored.next.map(|next| (row.line + 1, next));
                    line_colors = Some((row.line, colored.runs));
                }
                match &line_colors {
                    Some((line, runs)) if *line == row.line => {
                        if row.eol.is_some()
                            && let Some(last) = runs.last().filter(|r| r.end > row.end.col)
                        {
                            eol_color = last.kind;
                        }
                        syntax::row_runs(runs, row.start.col, row.end.col)
                    }
                    _ => Vec::new(),
                }
            };

            let styling = syntax::style_row(
                &colors,
                rules,
                &syntax::RowInput {
                    text: row.text(),
                    start_x,
                    cfg: layout.config(),
                    runs: &row_runs,
                    found: &row_found,
                    selected,
                    row_back,
                },
            );
            let mut text = Vec::new();
            let mut selected_text = Vec::new();
            for item in &styling.items {
                let tab_text;
                let mut label_x = item.x;
                let label = match &item.label {
                    Label::Text(text) => text.as_str(),
                    Label::Tab(width) => {
                        // The mark of a tab is a glyph for each column of its width.
                        let cols = tab_mark_columns(widths, *width);
                        // A tab in a very wide field of the TSV or CSV mode is drawn only where
                        // the window shows it; the head of a long arrow is placed at the true
                        // end of the tab below.
                        tab_text = if wide_long_arrow(&settings.tab_mark, cols) {
                            let first = scale.column_start(editor.scroll_x);
                            let shown = (f32::from(bounds.size.width) / cell).ceil() as u32 + 2;
                            let from = item.x.max(first.saturating_sub(one));
                            let to = (item.x + *width)
                                .saturating_sub(one)
                                .min(first + widths.to_x(shown));
                            label_x = from;
                            "\u{2500}".repeat(widths.to_columns(to.saturating_sub(from)) as usize)
                        } else {
                            settings.tab_mark.text(cols.min(MAX_TAB_MARK_COLUMNS))
                        };
                        tab_text.as_str()
                    }
                    Label::FullWidthSpace => FULL_WIDTH_SPACE_MARK,
                };
                // The width of each character of the label: the characters of text have their
                // own, and so do those of a custom tab mark; the arrows and the mark of a space
                // are a column each.
                let width_of = |c: char| match item.label {
                    Label::Text(_) => widths.width_of(c),
                    // the arrows are a column each, whatever the width rule says of them
                    Label::Tab(_) if !matches!(c, '\u{2192}' | '\u{2500}') => widths.width_of(c),
                    _ => one,
                };
                let (text_from, selected_from) = (text.len(), selected_text.len());
                if let Some(selected_style) = &item.selected {
                    place(
                        window,
                        &mut selected_text,
                        (label_x, label, selected_style),
                        width_of,
                        grid,
                        &shape_styled,
                    );
                }
                place(
                    window,
                    &mut text,
                    (label_x, label, &item.style),
                    width_of,
                    grid,
                    &shape_styled,
                );
                // A tab of a proportional font can be narrower than a column, or end inside one:
                // its mark is cut at the end of the tab, so it does not run into the next
                // character.
                if let Label::Tab(width) = item.label
                    && widths.is_table()
                {
                    let edge = item.x + width;
                    for placed in text[text_from..]
                        .iter_mut()
                        .chain(selected_text[selected_from..].iter_mut())
                    {
                        placed.clip = Some(edge);
                    }
                }
                if let Label::Tab(width) = item.label
                    && wide_long_arrow(&settings.tab_mark, widths.to_columns(width))
                {
                    let head = (item.x + width.saturating_sub(one), "\u{2192}");
                    if let Some(selected_style) = &item.selected {
                        place(
                            window,
                            &mut selected_text,
                            (head.0, head.1, selected_style),
                            |_: char| one,
                            grid,
                            &shape_styled,
                        );
                    }
                    place(
                        window,
                        &mut text,
                        (head.0, head.1, &item.style),
                        |_: char| one,
                        grid,
                        &shape_styled,
                    );
                }
            }
            let mut marks = Vec::new();
            let mut backs = styling.backs;
            let eof_style = eof_style(&colors.eof_entry);
            let eof_width = widths.to_x(EOF_MARK.chars().count() as u32);
            if row.is_eof_row {
                if marks_shown.eof {
                    backs.push((X::ZERO, eof_width, eof_style.back.unwrap_or_default()));
                    place(
                        window,
                        &mut marks,
                        (X::ZERO, EOF_MARK, &eof_style),
                        |_: char| one,
                        grid,
                        &shape_styled,
                    );
                }
            } else if let Some(eol) = row.eol {
                if marks_shown.eol {
                    // The mark is in its own color, or in the color of the text it ends.
                    // A search that matches the line break colors its mark (the match covers the
                    // line ending: `highlight_columns` gives the column of the mark).
                    let eol_found = row_found.iter().find(|r| r.0 == end_x).map(|r| r.2);
                    let around = syntax::entry_of(&colors, rules, eol_color, eol_found);
                    let mark = syntax::space_style(&colors.eol_entry, &around, &colors);
                    if let (Some(_), Some(back)) = (eol_found, mark.style.back) {
                        backs.push((end_x, end_x + one, back));
                    }
                    place(
                        window,
                        &mut marks,
                        (end_x, eol_mark(eol), &mark.style),
                        |_: char| one,
                        grid,
                        &shape_styled,
                    );
                }
            } else if !row.wrapped && row.line == last_line && marks_shown.eof {
                backs.push((end_x, end_x + eof_width, eof_style.back.unwrap_or_default()));
                place(
                    window,
                    &mut marks,
                    (end_x, EOF_MARK, &eof_style),
                    |_: char| one,
                    grid,
                    &shape_styled,
                );
            }
            let marked_cols = marked
                .as_ref()
                .filter(|m| m.line == row.start.line)
                .and_then(|m| {
                    let a = matsu_core::buffer::Pos::new(m.line, m.range.start);
                    let b = matsu_core::buffer::Pos::new(m.line, m.range.end);
                    let (a, b) = (
                        layout.pos_to_row(doc, a).ok()?,
                        layout.pos_to_row(doc, b).ok()?,
                    );
                    (a.row == row.row && b.row == row.row).then_some((a.x, b.x))
                });
            let has_number_area = show_line_numbers && !row.is_eof_row;
            let term = if has_number_area {
                match settings.line_term {
                    LineTerm::Line => Some(Term::Line),
                    LineTerm::Char(c) if c != '\0' => Some(Term::Char(Box::new(shape_number(
                        window,
                        &c.to_string(),
                        style.text,
                        style.bold,
                    )))),
                    _ => None,
                }
            } else {
                None
            };
            let number_back = style.background.unwrap_or(colors.line_number_background);
            painted.push(RowPaint {
                selection: selected,
                numbers,
                term,
                number_color: style.text,
                note_from: lines::gutter_note_from(
                    has_number_area && number_back != colors.background,
                    number_area_width,
                ),
                bookmarked,
                gutter_background: style.background,
                diff: diff.filter(|_| show_line_numbers).map(|m| (m, style.text)),
                row_background: (row_back != colors.background).then_some(row_back),
                backs,
                selected_backs: styling.selected_backs,
                underlines: styling.underlines,
                text,
                selected_text,
                marks,
                marked: marked_cols,
            });
        }

        // In a box selection, and in the free cursor mode, the caret can be right of the end of
        // the text.
        let options = matsu_commands::edit_options::get();
        let caret_x = editor
            .cursor
            .box_caret_col()
            .or(editor.cursor.free_col().filter(|_| options.free_cursor))
            .map_or(X::ZERO, cursor_x);
        // While the selected text is dragged, the caret shows where it would drop.
        let caret_at = editor.drop_caret.unwrap_or(editor.cursor.caret());
        let caret_row = match editor.drop_caret {
            Some(_) => layout.pos_to_row(doc, caret_at).ok(),
            None => caret_on_screen,
        };
        let caret = caret_row.and_then(|at| {
            at.row
                .checked_sub(first_row)
                .filter(|i| *i < painted.len())
                .map(|i| {
                    let overwrite = editor.document.read(cx).overwrite();
                    let shape = caret_shape(
                        options.dos_caret,
                        overwrite,
                        overwrite_caret_width(doc, layout, caret_at),
                        cell,
                        matsu_platform::caret_width::os_caret_width(),
                    );
                    (i, caret_x.max(at.x), shape)
                })
        });

        // ---- the ruler, the lines and the bracket pair
        let view_width = (f32::from(bounds.size.width) - gutter_width - SCROLLBAR_WIDTH).max(1.0);
        let scroll_x = editor.scroll_x;
        let max_columns = layout.config().max_columns();
        let caret_pos = editor.cursor.caret();
        // Text that is selected, or being selected, has no lines of the caret and no pair
        // (`IsTextSelecting`).
        let selecting = editor.cursor.has_selection() || editor.cursor.selecting_lock();
        let caret_total_x = caret_on_screen.map(|at| caret_x.max(at.x));

        // The right end of the selection, which the range of the horizontal scroll bar covers when
        // the text does not wrap (`GetRightEdgeForScrollBar`), and the caret of the free cursor.
        let selection_edge = editor
            .cursor
            .selection()
            .into_iter()
            .flat_map(|(from, to)| [from, to])
            .filter_map(|pos| layout.pos_to_row(doc, pos).ok().map(|at| at.x))
            .chain(options.free_cursor.then_some(caret_total_x).flatten())
            // A box selection can end right of the text: its corners have columns of their own.
            .chain(
                [
                    editor.cursor.box_anchor_col(),
                    editor.cursor.box_caret_col(),
                ]
                .into_iter()
                .flatten()
                .map(cursor_x),
            )
            .max()
            .map_or(0, |edge| widths.to_columns_ceil(edge));

        let mut lines_paint = LinesPaint::default();
        let vertical = colors.vert_line_entry;
        if vertical.disp {
            lines_paint.vertical = lines::vertical_xs(
                &settings.vert_lines,
                cell,
                scroll_x,
                view_width,
                max_columns,
                settings.vert_line_offset,
                vertical.bold,
            );
            lines_paint.vertical_dotted = vertical.underline;
            // A line in the color of the text's background is drawn by XOR to show.
            lines_paint.vertical_color = if vertical.text == colors.text_entry.back {
                lines::exor_color(rgb_of(colors.text_entry.back), rgb_of(vertical.back))
            } else {
                rgb_of(vertical.text)
            };
        }
        if colors.wrap_entry.disp {
            lines_paint.wrap = lines::wrap_line_x(max_columns, cell, scroll_x, view_width)
                .map(|x| (x, rgb_of(colors.wrap_entry.text)));
        }
        if colors.note_line_entry.disp {
            lines_paint.note = Some((
                lines::note_line_y(settings.note_line_offset, line_height),
                rgb_of(colors.note_line_entry.text),
            ));
        }
        let caret_line = colors.cursor_vline_entry;
        if caret_line.disp
            && !selecting
            && let Some(x) = caret_total_x
                .and_then(|at| lines::cursor_vline_x(scale.px(at), scroll_x, view_width))
        {
            lines_paint.caret_column.push(x);
            if caret_line.bold
                && let Some(second) = lines::cursor_vline_bold_x(x, view_width)
            {
                lines_paint.caret_column.push(second);
            }
            lines_paint.caret_column_color = rgb_of(caret_line.text);
        }
        if colors.underline_entry.disp
            && !selecting
            && let Some((i, _, _)) = caret
        {
            lines_paint.underline = Some((i, rgb_of(colors.underline_entry.text)));
        }

        let ruler_entry = colors.ruler_entry;
        let ruler_paint = (ruler_entry.disp && settings.ruler_px() > 0).then(|| {
            let height = settings.ruler_px();
            let ruler_scale = ruler::scale(height, cell, scroll_x, view_width, max_columns);
            let color = rgb_of(ruler_entry.text);
            let background = rgb_of(ruler_entry.back);
            // The numbers are a little smaller than the ruler is high (`lfHeight = 1 - height`).
            let size = px(height.saturating_sub(1).max(1) as f32);
            let numbers = ruler_scale
                .ticks
                .iter()
                .filter_map(|tick| {
                    let number: SharedString = tick.label?.to_string().into();
                    let runs = [run(&font, number.len(), color)];
                    let shaped = window.text_system().shape_line(number, size, &runs, None);
                    Some((tick.x + 2.0, shaped))
                })
                .collect();
            let focused = editor.focus_handle.is_focused(window);
            RulerPaint {
                height: height as f32,
                background,
                color,
                scale: ruler_scale,
                numbers,
                caret: caret_total_x
                    .and_then(|at| {
                        ruler::caret_mark(height, scale.px(at), cell, scroll_x, view_width)
                    })
                    .map(|mark| (mark, ruler::caret_color(background, focused))),
            }
        });

        let mut brackets = Vec::new();
        let bracket_entry = colors.bracket_entry;
        if bracket_entry.disp && !selecting && editor.focus_handle.is_focused(window) {
            // Every row whose top is above the bottom edge, the first one being cut by the scroll.
            let rows_shown = ((body_height - y_offset) / line_height).ceil().max(1.0) as usize;
            let screen = bracket_marks::Screen {
                first_row,
                last_row: first_row + rows_shown - 1,
                first_x: scale.column_start(scroll_x),
                // the end of the column that the right edge of the text area is in
                end_x: scale.column_start(scroll_x + view_width) + one,
            };
            let bracket_style = TextStyle::of(&bracket_entry, &colors);
            for mark in bracket_marks::marks(doc, layout, caret_pos, screen) {
                let Some(row) = mark
                    .row
                    .checked_sub(first_row)
                    .filter(|i| *i < painted.len())
                else {
                    continue;
                };
                let row_back =
                    syntax::row_background(&colors, mark.row, caret_row_index == Some(mark.row));
                brackets.push(BracketPaint {
                    row,
                    x: mark.x,
                    width: mark.width,
                    back: bracket_style.back.unwrap_or(row_back),
                    text: shape_styled(window, &mark.ch.to_string(), &bracket_style),
                });
            }
        }

        // What the screen readers get (`a11y_text.rs`): the rows move, nothing is copied. The
        // strings are made only when a screen reader asks.
        let window_scale = window.scale_factor();
        // Not the row of the overscan below the screen: its text is not seen, and a caret there is
        // out of the view. A row cut by the edge stays.
        rows.truncate(((body_height - y_offset) / line_height).ceil().max(0.0) as usize);
        let at = |pos| {
            layout
                .pos_to_row(doc, pos)
                .ok()
                .map(|r| a11y_text::Spot { row: r.row, pos })
        };
        // The caret is on the row it is drawn on: at the end of a wrapped row that is not the row
        // of its position.
        let focus = match caret_on_screen {
            Some(on) => Some(a11y_text::Spot {
                row: on.row,
                pos: editor.cursor.caret(),
            }),
            None => at(editor.cursor.caret()),
        };
        let anchor = editor
            .cursor
            .anchor()
            .filter(|_| !editor.cursor.is_box())
            .and_then(at);
        *editor.a11y_text.borrow_mut() = focus.map(|focus| a11y_text::Snapshot {
            rows,
            anchor: anchor.unwrap_or(focus),
            focus,
            columns: LayoutConfig {
                tab_width: layout.config().effective_tab_width(),
                width: layout.config().width.clone(),
                tsv: layout.config().tsv.clone(),
                ..LayoutConfig::default()
            },
            left: f32::from(bounds.origin.x) + gutter_width - scroll_x,
            top: f32::from(bounds.origin.y) + top_margin + y_offset,
            cell,
            line_height,
            scale: window_scale,
        });

        Prepaint {
            rows: painted,
            top_margin,
            ruler_px: settings.ruler_px() as f32,
            ruler: ruler_paint,
            lines: lines_paint,
            brackets,
            caret,
            colors,
            show_line_numbers,
            number_area_width,
            digits,
            bookmark_colored: marks_shown.bookmark,
            cell,
            scale,
            line_height,
            gutter_width,
            y_offset,
            vscroll,
            widest,
            total_rows: layout.row_count(),
            hbar_height,
            selection_edge,
            back_image: editor.back_paint(),
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        p: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.editor.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );

        let editor = self.editor.read(cx);
        let scroll_x = editor.scroll_x;
        let vscroll = p.vscroll;
        let dragging = matches!(editor.drag, super::Drag::Thumb { .. });
        // The split boxes: the pane has them when it is in a window that can split
        // (`SplitBoxOnOff`); the horizontal one is on the horizontal bar.
        let has_vbox = editor.split_host.is_some() && editor.split_boxes.vertical;
        let has_hbox =
            editor.split_host.is_some() && editor.split_boxes.horizontal && p.hbar_height > 0.0;
        let vbox_height = if has_vbox { SPLIT_BOX } else { 0.0 };
        let hbox_width = if has_hbox { SPLIT_BOX } else { 0.0 };
        // Without a horizontal bar the corner square is still under the vertical bar
        // (`CEditView::OnSize`: the bar is `nCyVScroll` short whatever the other bar does).
        let corner_gap = if p.hbar_height > 0.0 {
            0.0
        } else {
            HSCROLLBAR_HEIGHT
        };
        let metrics = Metrics {
            cell_width: p.cell,
            line_height: p.line_height,
            view_width: (f32::from(bounds.size.width) - p.gutter_width - SCROLLBAR_WIDTH).max(1.0),
            view_height: (f32::from(bounds.size.height) - p.top_margin - p.hbar_height).max(1.0),
            vbar_gap: corner_gap + vbox_height,
        };
        // While a huge file is scanned the bar covers the whole file, by bytes.
        let bar = editor
            .scan_scrollbar(&metrics, cx)
            .unwrap_or_else(|| Scrollbar::new(&metrics, p.total_rows, vscroll));

        let lh = px(p.line_height);
        let body_top = bounds.top() + px(p.top_margin);
        let origin_x = bounds.left() + px(p.gutter_width);
        let text_bounds = Bounds::new(
            point(origin_x, body_top),
            size(
                (bounds.size.width - px(p.gutter_width) - px(SCROLLBAR_WIDTH)).max(px(0.)),
                (bounds.size.height - px(p.top_margin) - px(p.hbar_height)).max(px(0.)),
            ),
        );
        let x_of = |x: X| origin_x + px(p.scale.px(x) - scroll_x);

        window.paint_quad(fill(bounds, rgb(p.colors.background)));
        // The background image, under everything that follows (`OnPaint`: `DrawBackImage` first).
        // A part with the background of the text is then left unpainted, so that the image shows.
        let back_frame = super::back_paint::Frame {
            bounds,
            gutter_width: p.gutter_width,
            top_margin: p.top_margin,
            ruler_px: p.ruler_px,
            right_bar: SCROLLBAR_WIDTH,
            bottom_bar: p.hbar_height,
            scroll: (scroll_x, vscroll.px_f64(p.line_height)),
            scale: window.scale_factor(),
        };
        let paint_back = |window: &mut Window, clip: Bounds<Pixels>| {
            if let Some(back) = &p.back_image {
                super::back_paint::paint(window, back, &back_frame, clip);
            }
        };
        super::back_paint::track(window, cx, p.back_image.as_ref());
        paint_back(window, bounds);
        let gutter_back = if p.show_line_numbers {
            p.colors.line_number_background
        } else {
            p.colors.background
        };
        // `CTextDrawer::DispLineNumber`: the line numbers have no background of their own over
        // the image when it is the background of the text.
        let shows_through = |color: u32| p.back_image.is_some() && color == p.colors.background;
        if !shows_through(gutter_back) {
            window.paint_quad(fill(
                Bounds::new(
                    point(bounds.left(), bounds.top() + px(p.ruler_px)),
                    size(
                        px(p.gutter_width),
                        (bounds.size.height - px(p.ruler_px)).max(px(0.)),
                    ),
                ),
                rgb(gutter_back),
            ));
        }

        for (i, row) in p.rows.iter().enumerate() {
            let y = body_top + px(p.y_offset) + lh * i as f32;
            if let Some(background) = row.gutter_background {
                let cell = Bounds::new(point(bounds.left(), y), size(px(p.gutter_width), lh));
                // The background and the image are given the same device pixels.
                let cell = if shows_through(background) {
                    super::back_paint::snapped(cell, back_frame.scale)
                } else {
                    cell
                };
                if shows_through(background) {
                    // The row's line number area has the background of the text while the rest
                    // of the area does not (`DispLineNumber`: `bTrans`): the image is under it.
                    // Where the area is the text's too, the image is there already.
                    if !shows_through(gutter_back) {
                        window.paint_quad(fill(cell, rgb(p.colors.background)));
                        paint_back(window, cell);
                    }
                } else {
                    window.paint_quad(fill(cell, rgb(background)));
                }
            }
            match gutter_mark(row.bookmarked, p.bookmark_colored, p.show_line_numbers) {
                GutterMark::None | GutterMark::Background => {}
                GutterMark::Line => window.paint_quad(fill(
                    Bounds::new(point(bounds.left() + px(1.), y), size(px(2.), lh)),
                    rgb(p.colors.line_number),
                )),
            }
            if let Some((mark, color)) = row.diff {
                for (dx, dy) in diff_mark::pixels(mark, f32::from(lh).round() as i32) {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left() + px(dx as f32), y + px(dy as f32)),
                            size(px(1.), px(1.)),
                        ),
                        rgb(color),
                    ));
                }
            }
            for (dx, number) in &row.numbers {
                number
                    .paint(
                        point(bounds.left() + px(2. + dx), y),
                        lh,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    )
                    .ok();
            }
            match &row.term {
                Some(Term::Line) => window.paint_quad(fill(
                    Bounds::new(
                        point(
                            bounds.left() + px(lines::term_line_x(p.number_area_width)),
                            y,
                        ),
                        size(px(1.), lh),
                    ),
                    rgb(row.number_color),
                )),
                Some(Term::Char(mark)) => {
                    mark.paint(
                        point(bounds.left() + px(lines::term_char_x(p.digits, p.cell)), y),
                        lh,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    )
                    .ok();
                }
                None => {}
            }
            // The note line goes on through the line number area, over the number.
            if let Some((offset, color)) = p.lines.note {
                window.paint_quad(fill(
                    Bounds::from_corners(
                        point(bounds.left() + px(row.note_from), y + px(offset)),
                        point(bounds.left() + px(p.gutter_width), y + px(offset + 1.)),
                    ),
                    rgb(color),
                ));
            }
        }

        // The dotted vertical lines of one row. `within` keeps the lines inside the columns of a
        // cell (`DispVerticalLines` with a range, as `DrawBracketPair` calls it).
        let paint_row_dots = |window: &mut Window, y: Pixels, within: Option<(Pixels, Pixels)>| {
            if !p.lines.vertical_dotted {
                return;
            }
            for &x in &p.lines.vertical {
                let x = origin_x + px(x);
                if within.is_some_and(|(left, right)| x < left || x >= right) {
                    continue;
                }
                paint_dots(window, x, y, bounds.top(), p);
            }
        };
        // The rows below the end of the document have no layout in Sakura, and are drawn like the
        // rows of text: the note line from the left edge, through the line number area, and the
        // vertical lines.
        let below = lines::rows_below_the_end(
            f32::from(text_bounds.size.height),
            p.y_offset,
            p.line_height,
            p.rows.len(),
        );
        if let Some((offset, color)) = p.lines.note {
            for i in p.rows.len()..p.rows.len() + below {
                let y = body_top + px(p.y_offset) + lh * i as f32;
                window.paint_quad(fill(
                    Bounds::from_corners(
                        point(bounds.left(), y + px(offset)),
                        point(bounds.left() + px(p.gutter_width), y + px(offset + 1.)),
                    ),
                    rgb(color),
                ));
            }
        }

        window.with_content_mask(
            Some(ContentMask {
                bounds: text_bounds,
            }),
            |window| {
                for (i, row) in p.rows.iter().enumerate() {
                    let y = body_top + px(p.y_offset) + lh * i as f32;
                    if let Some(back) = row.row_background {
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(text_bounds.left(), y),
                                point(text_bounds.right(), y + lh),
                            ),
                            rgb(back),
                        ));
                    }
                    for &(from, to, color) in row.backs.iter().filter(|b| !shows_through(b.2)) {
                        window.paint_quad(fill(
                            Bounds::from_corners(point(x_of(from), y), point(x_of(to), y + lh)),
                            rgb(color),
                        ));
                    }
                    if let Some((from, to)) = row.selection {
                        window.paint_quad(fill(
                            Bounds::from_corners(point(x_of(from), y), point(x_of(to), y + lh)),
                            rgb(p.colors.selection),
                        ));
                    }
                    // The selected parts of the pieces have the selection mixed with their colors.
                    for &(from, to, color) in &row.selected_backs {
                        window.paint_quad(fill(
                            Bounds::from_corners(point(x_of(from), y), point(x_of(to), y + lh)),
                            rgb(color),
                        ));
                    }
                    // The note lines go over the backgrounds, under the text.
                    if let Some((offset, color)) = p.lines.note {
                        let line_y = y + px(offset);
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(text_bounds.left(), line_y),
                                point(text_bounds.right(), line_y + px(1.)),
                            ),
                            rgb(color),
                        ));
                    }
                    paint_row_dots(window, y, None);
                    for &(from, to, color) in &row.underlines {
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(x_of(from), y + lh - px(3.)),
                                point(x_of(to), y + lh - px(2.)),
                            ),
                            rgb(color),
                        ));
                    }
                    for placed in &row.marks {
                        paint_placed(window, cx, placed, &x_of, y, lh);
                    }
                    // Selected text has its own color when the selection says so: the pieces in
                    // that color are painted inside the selection, the others outside it.
                    let inside = row.selection.map(|(from, to)| {
                        Bounds::from_corners(point(x_of(from), y), point(x_of(to), y + lh))
                    });
                    let masks: Vec<(Bounds<Pixels>, &Vec<Placed>)> = match inside {
                        Some(inside) if !row.selected_text.is_empty() => {
                            let (left, right) = (text_bounds.left(), text_bounds.right());
                            vec![
                                (
                                    Bounds::from_corners(
                                        point(left, y),
                                        point(inside.left().max(left), y + lh),
                                    ),
                                    &row.text,
                                ),
                                (inside, &row.selected_text),
                                (
                                    Bounds::from_corners(
                                        point(inside.right().min(right), y),
                                        point(right, y + lh),
                                    ),
                                    &row.text,
                                ),
                            ]
                        }
                        _ => vec![(text_bounds, &row.text)],
                    };
                    for (mask, pieces) in masks {
                        let mask = mask.intersect(&text_bounds);
                        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                            for placed in pieces {
                                paint_placed(window, cx, placed, &x_of, y, lh);
                            }
                        });
                    }
                    if let Some((from, to)) = row.marked {
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(x_of(from), y + lh - px(2.)),
                                point(x_of(to), y + lh - px(1.)),
                            ),
                            rgb(p.colors.text),
                        ));
                    }
                    // The brackets of the pair: the character again, in the color of `BRC`.
                    for bracket in p.brackets.iter().filter(|b| b.row == i) {
                        let cell = Bounds::from_corners(
                            point(x_of(bracket.x), y),
                            point(x_of(bracket.x + bracket.width), y + lh),
                        );
                        // The rectangle that clears the cell and the image painted in it are
                        // given the same whole device pixels: GPUI paints the edge of a
                        // rectangle that is between two pixels partly, which the image (cut to
                        // whole pixels) would not cover.
                        let cell = if shows_through(bracket.back) {
                            super::back_paint::snapped(cell, back_frame.scale)
                        } else {
                            cell
                        };
                        if shows_through(bracket.back) {
                            // `DrawBracketPair`: the cell gets the image again, under the
                            // character, so that the first one (drawn with the row, in the
                            // colors of the syntax) is gone. (`DrawBackImage` paints the
                            // background of the text first.)
                            window.paint_quad(fill(cell, rgb(p.colors.background)));
                            paint_back(window, cell);
                        } else {
                            window.paint_quad(fill(cell, rgb(bracket.back)));
                        }
                        // `DispNoteLine` and `DispVerticalLines` again over the cell, whatever
                        // its background (the cell was painted over them).
                        if let Some((offset, color)) = p.lines.note {
                            window.paint_quad(fill(
                                Bounds::from_corners(
                                    point(cell.left(), y + px(offset)),
                                    point(cell.right(), y + px(offset + 1.)),
                                ),
                                rgb(color),
                            ));
                        }
                        paint_row_dots(window, y, Some((cell.left(), cell.right())));
                        bracket
                            .text
                            .paint(
                                point(x_of(bracket.x), y),
                                lh,
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            )
                            .ok();
                    }
                }
                for i in p.rows.len()..p.rows.len() + below {
                    let y = body_top + px(p.y_offset) + lh * i as f32;
                    if let Some((offset, color)) = p.lines.note {
                        let line_y = y + px(offset);
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(text_bounds.left(), line_y),
                                point(text_bounds.right(), line_y + px(1.)),
                            ),
                            rgb(color),
                        ));
                    }
                    if p.lines.vertical_dotted {
                        for &x in &p.lines.vertical {
                            paint_dots(window, origin_x + px(x), y, bounds.top(), p);
                        }
                    }
                }
                // The vertical lines at given columns, whole (not row by row), over the text as
                // Sakura draws them; a dotted line was drawn with each row.
                if !p.lines.vertical_dotted {
                    for &x in &p.lines.vertical {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(origin_x + px(x), body_top),
                                size(px(1.), text_bounds.size.height),
                            ),
                            rgb(p.lines.vertical_color),
                        ));
                    }
                }
                // The vertical line at the wrap column (`DispWrapLine`), after those.
                if let Some((x, color)) = p.lines.wrap {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(origin_x + px(x), body_top),
                            size(px(1.), text_bounds.size.height),
                        ),
                        rgb(color),
                    ));
                }
                // The line of the caret column goes first, so that the underline of the caret
                // line is over it (`CaretUnderLineON`).
                for &x in &p.lines.caret_column {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(origin_x + px(x), body_top),
                            size(px(1.), text_bounds.size.height),
                        ),
                        rgb(p.lines.caret_column_color),
                    ));
                }
                if let Some((row_index, color)) = p.lines.underline {
                    let y = body_top
                        + px(p.y_offset)
                        + lh * row_index as f32
                        + px(lines::underline_y(p.line_height));
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            point(text_bounds.left(), y),
                            point(text_bounds.right(), y + px(1.)),
                        ),
                        rgb(color),
                    ));
                }
                if let Some((i, at, shape)) = p.caret
                    && focus_handle.is_focused(window)
                {
                    let y = body_top + px(p.y_offset) + lh * i as f32;
                    // Sakura: a bar in insert mode and a block as wide as the char in overwrite
                    // mode, or the MS-DOS style (`CCaret::ShowEditCaret`, see `caret_shape`). The
                    // block is see-through to show the char; it sits at the bottom of the row.
                    let (width, height, color) = match shape {
                        CaretShape::Bar { width } => (px(width), lh, rgb(p.colors.caret)),
                        CaretShape::Block { width, half } => (
                            px(p.scale.px(width)),
                            if half { lh / 2. } else { lh },
                            gpui::rgba((p.colors.caret << 8) | CARET_BLOCK_ALPHA),
                        ),
                    };
                    window.paint_quad(fill(
                        Bounds::new(point(x_of(at), y + lh - height), size(width, height)),
                        color,
                    ));
                }
            },
        );

        // The space above the first row and the ruler in it. They are over the rows, because the
        // text is scrolled by pixels and the first row may reach up into them.
        if p.top_margin > 0.0 {
            let band = |top: f32, height: f32| {
                Bounds::new(
                    point(bounds.left(), bounds.top() + px(top)),
                    size(bounds.size.width - px(SCROLLBAR_WIDTH), px(height)),
                )
            };
            window.paint_quad(fill(band(0.0, p.top_margin), rgb(p.colors.background)));
            // The image goes on over it, so that the first row does not reach up into the
            // margin (without an image the band is the background).
            paint_back(
                window,
                Bounds::new(
                    bounds.origin,
                    size(bounds.size.width - px(SCROLLBAR_WIDTH), px(p.top_margin)),
                ),
            );
            if p.show_line_numbers && !shows_through(p.colors.line_number_background) {
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left(), bounds.top() + px(p.ruler_px)),
                        size(px(p.gutter_width), px(p.top_margin - p.ruler_px)),
                    ),
                    rgb(p.colors.line_number_background),
                ));
            }
        }
        if let Some(ruler) = &p.ruler {
            let top = bounds.top();
            window.paint_quad(fill(
                Bounds::new(
                    bounds.origin,
                    size(bounds.size.width - px(SCROLLBAR_WIDTH), px(ruler.height)),
                ),
                rgb(ruler.background),
            ));
            let strip = Bounds::from_corners(
                point(origin_x, top),
                point(text_bounds.right(), top + px(ruler.height)),
            );
            window.with_content_mask(Some(ContentMask { bounds: strip }), |window| {
                let scale = &ruler.scale;
                // The scale has a line for each column, and none of them touch: they are one
                // layer, which GPUI draws without working out how each one overlaps the others
                // (that costs more than drawing them does, with a hundred lines every frame).
                window.paint_layer(strip, |window| {
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            point(origin_x + px(scale.base_from), top + px(scale.base_y)),
                            point(origin_x + px(scale.base_to), top + px(scale.base_y + 1.0)),
                        ),
                        rgb(ruler.color),
                    ));
                    for tick in &scale.ticks {
                        let x = origin_x + px(tick.x.round());
                        window.paint_quad(fill(
                            Bounds::from_corners(
                                point(x, top + px(tick.top)),
                                point(x + px(1.), top + px(scale.base_y)),
                            ),
                            rgb(ruler.color),
                        ));
                    }
                    for (x, number) in &ruler.numbers {
                        number
                            .paint(
                                point(origin_x + px(*x), top - px(1.)),
                                px(ruler.height),
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            )
                            .ok();
                    }
                });
                if let Some(((x0, x1, y0, y1), color)) = ruler.caret {
                    window.paint_quad(fill(
                        Bounds::from_corners(
                            point(origin_x + px(x0), top + px(y0)),
                            point(origin_x + px(x1), top + px(y1)),
                        ),
                        rgb(color),
                    ));
                }
            });
        }

        let bar_left = bounds.right() - px(SCROLLBAR_WIDTH);
        let vbar_top = f32::from(body_top) + vbox_height;
        let vbar_len = Scrollbar::bar_length(&metrics);
        paint_vscrollbar(
            window,
            &bar,
            (f32::from(bar_left), vbar_top, vbar_len),
            dragging,
        );
        let vbox = has_vbox.then(|| super::split_box::BoxRect {
            left: f32::from(bar_left),
            top: f32::from(body_top),
            width: SCROLLBAR_WIDTH,
            height: SPLIT_BOX,
        });
        let hbox = has_hbox.then(|| super::split_box::BoxRect {
            left: f32::from(bounds.left()),
            top: f32::from(bounds.bottom()) - p.hbar_height,
            width: SPLIT_BOX,
            height: HSCROLLBAR_HEIGHT,
        });
        for (rect, kind) in [
            (vbox, super::split_box::BoxKind::Vertical),
            (hbox, super::split_box::BoxKind::Horizontal),
        ] {
            if let Some(rect) = rect {
                paint_split_box(window, &rect, kind);
            }
        }
        // The corner where the bars meet, which Sakura fills with a placeholder (the size box when
        // there is a place for one, which this window has none of).
        window.paint_quad(fill(
            Bounds::new(
                point(bar_left, bounds.bottom() - px(HSCROLLBAR_HEIGHT)),
                size(px(SCROLLBAR_WIDTH), px(HSCROLLBAR_HEIGHT)),
            ),
            rgb(super::split_box::FACE),
        ));

        let hbar_paint = (p.hbar_height > 0.0).then(|| super::hscroll::BarPaint {
            left: f32::from(bounds.left()) + hbox_width,
            top: f32::from(bounds.bottom()) - p.hbar_height,
            width: (f32::from(bounds.size.width) - SCROLLBAR_WIDTH - hbox_width).max(0.0),
        });
        let paint_info = PaintInfo {
            origin_x: f32::from(origin_x),
            origin_y: f32::from(body_top),
            scrollbar_left: f32::from(bar_left),
            hbar: hbar_paint,
            vbar_top,
            vbar_len,
            vbox,
            hbox,
        };
        let widest = p.widest;
        let selection_edge = p.selection_edge;
        let redraw = self.editor.update(cx, |editor, cx| {
            let mut redraw = false;
            let measured_before = editor.metrics;
            editor.metrics = metrics;
            // The offset into the top row is in pixels: a new row height can leave it more than a
            // row, so it is made again for the new height (the row stays the top row).
            editor.renormalize_vscroll();
            if measured_before.line_height != metrics.line_height
                || measured_before.cell_width != metrics.cell_width
            {
                // A new font size: the caret may have left the view.
                editor.ensure_caret_visible(cx);
                redraw = true;
            }
            editor.paint = Some(paint_info);
            editor.widest_cols = widest;
            editor.h_selection_edge = selection_edge;
            if hbar_paint.is_some() {
                // `AdjustScrollBars`: with everything in view the view is at the left.
                let before = editor.scroll_x;
                editor.h_scroll_settle();
                redraw |= editor.scroll_x != before;
            }
            // Wrapping at the right edge: the width is known only now.
            if editor.layout_is_stale() {
                redraw = true;
            }
            if redraw {
                cx.notify();
            }
            redraw
        });
        // `notify` during a paint does not draw again by itself.
        if redraw {
            window.request_animation_frame();
        }
        let editor = self.editor.read(cx);
        if let Some((bar, at)) = editor.h_scrollbar() {
            let dragging = matches!(editor.drag, super::Drag::HThumb { .. });
            paint_hscrollbar(window, &bar, at, dragging);
        }
    }
}

/// The dots of a dotted vertical line at `x` in the row that starts at `y`: one pixel in two, on the
/// same pixel rows in every row of text (`DispVerticalLines`).
fn paint_dots(window: &mut Window, x: Pixels, y: Pixels, top: Pixels, p: &Prepaint) {
    for dot in lines::dotted_ys(f32::from(y - top), p.line_height) {
        window.paint_quad(fill(
            Bounds::new(point(x, top + px(dot)), size(px(1.), px(1.))),
            rgb(p.lines.vertical_color),
        ));
    }
}

/// The vertical scroll bar at `(left, top, length)`: the arrow buttons and the track, and the thumb
/// when there is something to scroll to.
fn paint_vscrollbar(window: &mut Window, bar: &Scrollbar, at: (f32, f32, f32), dragging: bool) {
    const TRACK: u32 = 0xf3f3f3;
    let (left, top, len) = at;
    window.paint_quad(fill(
        Bounds::new(point(px(left), px(top)), size(px(SCROLLBAR_WIDTH), px(len))),
        rgb(TRACK),
    ));
    let enabled = bar.thumb_height < bar.track_height - 0.5;
    let glyph = if enabled { 0x606060 } else { 0xbfbfbf };
    // A small triangle in each arrow button, made of strips one pixel high.
    for (button_top, toward_top) in [(top, true), (top + len - VSCROLL_ARROW, false)] {
        let center_x = left + SCROLLBAR_WIDTH / 2.0;
        let center_y = button_top + VSCROLL_ARROW / 2.0;
        for j in 0..4 {
            let wide = 1.0 + 2.0 * j as f32;
            let y = if toward_top {
                center_y - 2.0 + j as f32
            } else {
                center_y + 1.0 - j as f32
            };
            window.paint_quad(fill(
                Bounds::new(
                    point(px(center_x - wide / 2.0), px(y)),
                    size(px(wide), px(1.)),
                ),
                rgb(glyph),
            ));
        }
    }
    window.paint_quad(
        fill(
            Bounds::new(
                point(px(left + 3.), px(top + VSCROLL_ARROW + bar.thumb_top)),
                size(px(SCROLLBAR_WIDTH - 6.), px(bar.thumb_height)),
            ),
            if dragging {
                rgb(0x8c8c8c)
            } else {
                rgb(0xc2c2c2)
            },
        )
        .corner_radii(px(4.)),
    );
}

/// A split box (`CSplitBoxWnd::OnPaint`).
fn paint_split_box(
    window: &mut Window,
    at: &super::split_box::BoxRect,
    kind: super::split_box::BoxKind,
) {
    for (x, y, w, h, color) in super::split_box::parts(kind) {
        window.paint_quad(fill(
            Bounds::new(point(px(at.left + x), px(at.top + y)), size(px(w), px(h))),
            rgb(color),
        ));
    }
}

/// The horizontal scroll bar: the arrow buttons and the track, and the thumb when there is
/// something to scroll to.
fn paint_hscrollbar(
    window: &mut Window,
    bar: &HScrollbar,
    at: super::hscroll::BarPaint,
    dragging: bool,
) {
    const TRACK: u32 = 0xf3f3f3;
    let (left, top) = (px(at.left), px(at.top));
    let height = px(HSCROLLBAR_HEIGHT);
    window.paint_quad(fill(
        Bounds::new(point(left, top), size(px(at.width), height)),
        rgb(TRACK),
    ));
    let glyph = if bar.enabled() { 0x606060 } else { 0xbfbfbf };
    // A small triangle in each arrow button, made of strips one pixel wide.
    for (button_left, toward_left) in [(at.left, true), (at.left + at.width - HSCROLL_ARROW, false)]
    {
        let center_x = button_left + HSCROLL_ARROW / 2.0;
        let center_y = at.top + HSCROLLBAR_HEIGHT / 2.0;
        for j in 0..4 {
            // The tip is one strip, and each strip toward the base is two pixels taller.
            let tall = 1.0 + 2.0 * j as f32;
            let x = if toward_left {
                center_x - 2.0 + j as f32
            } else {
                center_x + 1.0 - j as f32
            };
            window.paint_quad(fill(
                Bounds::new(
                    point(px(x), px(center_y - tall / 2.0)),
                    size(px(1.), px(tall)),
                ),
                rgb(glyph),
            ));
        }
    }
    if bar.enabled() {
        window.paint_quad(
            fill(
                Bounds::new(
                    point(left + px(HSCROLL_ARROW + bar.thumb_left), top + px(3.)),
                    size(px(bar.thumb_width), px(HSCROLLBAR_HEIGHT - 6.)),
                ),
                if dragging {
                    rgb(0x8c8c8c)
                } else {
                    rgb(0xc2c2c2)
                },
            )
            .corner_radii(px(4.)),
        );
    }
}

/// The width of the caret in overwrite mode. Sakura (`CCaret::ShowEditCaret`) makes it as wide as
/// the char under the caret (`GetLayoutXOfChar`), and one half-width column at the end of a line
/// or the document and over a tab (`CCaret.cpp`: `GetHankakuDx()` there).
pub(super) fn overwrite_caret_width(
    doc: &matsu_core::buffer::Document,
    layout: &matsu_layout::DocumentLayout,
    caret: matsu_core::buffer::Pos,
) -> X {
    let widths = &layout.config().width;
    let Some(c) = doc
        .rest_of_line(caret.line, caret.col, 8)
        .ok()
        .flatten()
        .and_then(|(rest, _)| rest.chars().next())
    else {
        return widths.to_x(1);
    };
    if c == '\t' {
        return widths.to_x(1);
    }
    // The width of the char itself, not the distance to the next position: at the end of a
    // wrapped row the next position is on the next row.
    // `if( 0 < nKeta ) nCaretWidth = GetCharPxWidth(nKeta)`: a char of no width keeps the
    // half-width column. A narrow letter of a proportional font is as narrow as it is.
    let width = widths.width_of(c);
    if width > X::ZERO {
        width
    } else {
        widths.to_x(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eof_is_drawn_in_a_box_of_its_own_colors() {
        // Sakura's default: cyan text on black (`CShareData::InitTypeConfig`, the entry EOF), as in
        // the box of `sakura-open-ja.png`.
        let colors = crate::settings::ViewSettings::default().colors;
        let style = eof_style(&colors.eof_entry);
        assert_eq!(style.text, 0x00ffff);
        assert_eq!(style.back, Some(0x000000));
        assert!(!style.bold && !style.underline);
        assert_eq!(EOF_MARK.chars().count(), 5);
    }

    #[test]
    fn each_line_ending_has_its_own_mark() {
        assert_eq!(eol_mark(Eol::CrLf), "↵");
        assert_eq!(eol_mark(Eol::Cr), "←");
        assert_eq!(eol_mark(Eol::Lf), "↓");
        assert_eq!(eol_mark(Eol::Nel), "↙");
        assert_eq!(eol_mark(Eol::Ls), "↙");
        assert_eq!(eol_mark(Eol::Ps), "↙");
    }

    use matsu_core::buffer::{Document, Pos};
    use matsu_layout::{DocumentLayout, WidthRule, Widths};

    /// `X` in a column: what the view's layout has without character spacing.
    const PER_COLUMN: u32 = 64;

    /// `n` columns as `X`.
    fn col(n: u32) -> X {
        X::from_raw(n * PER_COLUMN)
    }

    fn widths() -> Widths {
        Widths::grid_scaled(WidthRule::default(), PER_COLUMN)
    }

    /// The layout settings of the view.
    fn config() -> matsu_layout::LayoutConfig {
        matsu_layout::LayoutConfig {
            width: widths(),
            ..Default::default()
        }
    }

    fn block(text: &str, at: Pos) -> X {
        let doc = Document::from_utf8(text.as_bytes().to_vec()).unwrap();
        let layout = DocumentLayout::laid_out(&doc, config()).unwrap();
        overwrite_caret_width(&doc, &layout, at)
    }

    #[test]
    fn the_block_is_as_wide_as_the_char_under_the_caret() {
        // Sakura: CCaret::ShowEditCaret
        assert_eq!(block("abc", Pos::new(0, 1)), col(1));
        assert_eq!(block("a日c", Pos::new(0, 1)), col(2));
        assert_eq!(block("a😀c", Pos::new(0, 1)), col(2));
    }

    #[test]
    fn the_block_over_a_csv_comma_is_the_width_of_the_comma() {
        let doc = Document::from_utf8(b"abc,d\n".to_vec()).unwrap();
        let config = matsu_layout::LayoutConfig {
            tsv: matsu_layout::TsvStops::from_lines(
                matsu_layout::TsvMode::Csv,
                &widths(),
                ["abcdefgh,d"],
            ),
            ..config()
        };
        let layout = DocumentLayout::laid_out(&doc, config).unwrap();
        assert_eq!(overwrite_caret_width(&doc, &layout, Pos::new(0, 3)), col(1));
    }

    #[test]
    fn the_block_is_one_column_at_a_line_end_a_tab_and_the_end_of_the_document() {
        assert_eq!(block("ab\ncd", Pos::new(0, 2)), col(1));
        assert_eq!(block("a\tb", Pos::new(0, 1)), col(1));
        assert_eq!(block("ab", Pos::new(0, 2)), col(1));
        assert_eq!(block("", Pos::new(0, 0)), col(1));
    }

    #[test]
    fn the_block_over_a_narrow_letter_of_a_proportional_font_is_that_narrow() {
        // `i` is 32 X, `m` 107: the block does not cover the next character
        let doc = Document::from_utf8(b"imx".to_vec()).unwrap();
        let config = matsu_layout::LayoutConfig {
            width: proportional(),
            ..Default::default()
        };
        let layout = DocumentLayout::laid_out(&doc, config).unwrap();
        let at = |col| overwrite_caret_width(&doc, &layout, Pos::new(0, col)).raw();
        assert_eq!((at(0), at(1), at(2)), (32, 107, 64));
        // the end of the line is one half-width column
        assert_eq!(at(3), 64);
    }

    #[test]
    fn the_block_keeps_its_width_at_the_end_of_a_wrapped_row() {
        let doc = Document::from_utf8("ab日c".as_bytes().to_vec()).unwrap();
        let config = matsu_layout::LayoutConfig {
            wrap: matsu_layout::Wrap::Columns(4),
            ..config()
        };
        let layout = DocumentLayout::laid_out(&doc, config).unwrap();
        assert_eq!(overwrite_caret_width(&doc, &layout, Pos::new(0, 2)), col(2));
    }

    #[test]
    fn a_bookmarked_line_shows_its_mark_the_way_sakura_draws_it() {
        use GutterMark::*;
        assert_eq!(gutter_mark(false, true, true), None);
        assert_eq!(gutter_mark(true, true, true), Background);
        // without the bookmark color a vertical line marks the line
        assert_eq!(gutter_mark(true, false, true), Line);
        assert_eq!(gutter_mark(true, false, false), Line);
        // the color is drawn with the line number, which is not there
        assert_eq!(gutter_mark(true, true, false), None);
    }

    fn colors() -> Colors {
        Colors {
            text: 0x000000,
            background: 0xfffbf0,
            line_number: 0x0000ff,
            line_number_background: 0xefefef,
            caret: 0,
            selection: 0,
            selection_text: 0,
            tab: 0,
            full_width_space: 0,
            eol: 0,
            eof: 0,
            bookmark: 0xfffbf0,
            bookmark_background: 0x0080c0,
            modified: 0x0000ff,
            modified_background: 0xefefef,
            line_number_bold: false,
            bookmark_bold: false,
            modified_bold: true,
            diff_append: diff_color_of(0x0000d2, 0xa2d0ff),
            diff_change: diff_color_of(0x006f00, 0xbdfdc0),
            diff_delete: diff_color_of(0xd56a00, 0xffe9ac),
            ..crate::settings::ViewSettings::default().colors
        }
    }

    fn diff_color_of(text: u32, background: u32) -> DiffColor {
        DiffColor {
            text,
            background,
            bold: false,
            shown: true,
        }
    }

    fn marks(bookmark: bool, modified: bool) -> Marks {
        Marks {
            tab: true,
            full_width_space: true,
            eol: true,
            eof: true,
            bookmark,
            modified,
        }
    }

    #[test]
    fn a_modified_line_number_is_bold_by_default() {
        let c = colors();
        let m = marks(true, true);
        let plain = gutter_style(&c, m, false, false, None, true);
        assert_eq!(
            (plain.text, plain.background, plain.bold),
            (0x0000ff, None, false)
        );
        // Sakura's default colors differ only in bold
        let modified = gutter_style(&c, m, false, true, None, true);
        assert_eq!(modified.text, 0x0000ff);
        assert_eq!(modified.background, Some(0xefefef));
        assert!(modified.bold);
    }

    #[test]
    fn a_modified_line_takes_the_colors_of_the_modified_line_entry() {
        let c = Colors {
            modified: 0xff0000,
            modified_background: 0x00ff00,
            ..colors()
        };
        let style = gutter_style(&c, marks(true, true), false, true, None, true);
        assert_eq!((style.text, style.background), (0xff0000, Some(0x00ff00)));
        // switched off in the settings: the line number as usual
        let style = gutter_style(&c, marks(true, false), false, true, None, true);
        assert_eq!(
            (style.text, style.background, style.bold),
            (0x0000ff, None, false)
        );
        // without line numbers there is nothing to color
        let style = gutter_style(&c, marks(true, true), false, true, None, false);
        assert_eq!(style.background, None);
    }

    #[test]
    fn a_bookmark_color_wins_unless_it_is_the_line_numbers_own() {
        let c = Colors {
            modified: 0xff0000,
            modified_background: 0x00ff00,
            ..colors()
        };
        // the bookmark has its own colors: they stay; bold is the modified line's, because the
        // bookmark is as bold as the line number (`cGyouType.IsBoldFont() == cColorType.IsBoldFont()`)
        let style = gutter_style(&c, marks(true, true), true, true, None, true);
        assert_eq!(
            (style.text, style.background, style.bold),
            (0xfffbf0, Some(0x0080c0), true)
        );
        // a bookmark whose text and background are the line number's own gets the modified ones
        let same = Colors {
            bookmark: c.line_number,
            bookmark_background: c.line_number_background,
            ..c
        };
        let style = gutter_style(&same, marks(true, true), true, true, None, true);
        assert_eq!(
            (style.text, style.background, style.bold),
            (0xff0000, Some(0x00ff00), true)
        );
        // a bookmark without its color shown: the modified line's colors
        let style = gutter_style(&c, marks(false, true), true, true, None, true);
        assert_eq!((style.text, style.background), (0xff0000, Some(0x00ff00)));
        // a bookmark and no modification: the bookmark's colors
        let style = gutter_style(&c, marks(true, true), true, false, None, true);
        assert_eq!((style.text, style.background), (0xfffbf0, Some(0x0080c0)));
    }

    #[test]
    fn a_diff_mark_colors_the_line_number() {
        let c = colors();
        let m = marks(true, true);
        let style = gutter_style(&c, m, false, false, Some(DiffMark::Change), true);
        assert_eq!((style.text, style.background), (0x006f00, Some(0xbdfdc0)));
        // the end of the file has the color of a deletion
        let style = gutter_style(&c, m, false, false, Some(DiffMark::DeleteEx), true);
        assert_eq!((style.text, style.background), (0xd56a00, Some(0xffe9ac)));
        // without line numbers there is nothing to color
        let style = gutter_style(&c, m, false, false, Some(DiffMark::Append), false);
        assert_eq!(style.background, None);
        // a color that is not shown leaves the line number alone
        let hidden = Colors {
            diff_append: DiffColor {
                shown: false,
                ..c.diff_append
            },
            ..c
        };
        let style = gutter_style(&hidden, m, false, false, Some(DiffMark::Append), true);
        assert_eq!((style.text, style.background), (0x0000ff, None));
    }

    #[test]
    fn a_bookmark_wins_over_a_diff_mark_and_a_modified_line_passes_its_bold_on() {
        let c = colors();
        let m = marks(true, true);
        let style = gutter_style(&c, m, true, false, Some(DiffMark::Append), true);
        assert_eq!((style.text, style.background), (0xfffbf0, Some(0x0080c0)));
        // a modified line with a diff mark: the colors of the mark, bold from the modified line
        // because the mark is as bold as the line number
        let style = gutter_style(&c, m, false, true, Some(DiffMark::Append), true);
        assert_eq!(
            (style.text, style.background, style.bold),
            (0x0000d2, Some(0xa2d0ff), true)
        );
        // a diff mark of its own bold keeps it
        let bold = Colors {
            diff_append: DiffColor {
                bold: true,
                ..c.diff_append
            },
            ..c
        };
        let style = gutter_style(
            &bold,
            marks(true, false),
            false,
            true,
            Some(DiffMark::Append),
            true,
        );
        assert!(style.bold);
    }

    /// The x of each character as `place` puts it: the cell of its column, whatever the advance
    /// of the font is.
    fn xs(first: u32, label: &str, cell: f32) -> Vec<(char, f32)> {
        let scale = XScale::new(cell, PER_COLUMN);
        glyph_cells(col(first), label, |c| widths().width_of(c))
            .into_iter()
            .map(|(x, c, _)| (c, scale.px(x)))
            .collect()
    }

    /// The advance of `label` in a font whose half-width glyph is `half` and full-width one is
    /// `full` wide.
    fn advance(label: &str, half: f32, full: f32) -> f32 {
        let widths = matsu_layout::WidthRule::default();
        label
            .chars()
            .map(|c| if widths.columns(c) == 2 { full } else { half })
            .sum()
    }

    fn width_of_label(label: &str) -> X {
        label.chars().map(|c| widths().width_of(c)).sum()
    }

    #[test]
    fn a_font_with_twice_the_half_width_in_full_width_is_one_piece() {
        // BIZ UDGothic, MS Gothic: 7.2 and 14.4
        let label = "拡張機能abc";
        let w = advance(label, 7.2, 14.4);
        assert!(fits_width(
            w,
            width_of_label(label),
            XScale::new(7.2, PER_COLUMN)
        ));
    }

    #[test]
    fn a_font_with_other_proportions_is_drawn_character_by_character() {
        // the user's Mac: a digit of 7.2 (the column) and a full-width glyph of 12.9
        let label = "拡張機能を追加して";
        let w = advance(label, 7.2, 12.9);
        let scale = XScale::new(7.2, PER_COLUMN);
        assert!(!fits_width(w, width_of_label(label), scale));
        // each character starts at its column, however wide the glyphs before it are
        for (i, (c, x)) in xs(3, label, 7.2).iter().enumerate() {
            let want = (3 + 2 * i as u32) as f32 * 7.2;
            assert_eq!(*x, want, "{c:?}");
        }
        // a line of 52 characters ends at its column: 104 columns, not 52 glyphs of 12.9
        let long: String = "あ".repeat(52);
        assert!(!fits_width(
            advance(&long, 7.2, 12.9),
            col(104),
            XScale::new(7.2, PER_COLUMN)
        ));
        assert_eq!(xs(0, &long, 7.2).last().map(|g| g.1), Some(51.0 * 14.4));
    }

    #[test]
    fn mixed_width_combining_emoji_and_tab_have_the_columns_of_the_layout() {
        // half, full, a combining mark (a cell of its own), a surrogate pair (full), a space
        let label = "a拡\u{301}😀 b";
        let cols: Vec<(X, X)> = glyph_cells(X::ZERO, label, |c| widths().width_of(c))
            .iter()
            .map(|g| (g.0, g.2))
            .collect();
        let want: Vec<(X, X)> = [(0, 1), (1, 2), (3, 1), (4, 2), (6, 1), (7, 1)]
            .iter()
            .map(|&(at, width)| (col(at), col(width)))
            .collect();
        assert_eq!(cols, want);
        // a tab takes the columns to the next stop
        let cfg = config();
        assert_eq!(
            glyph_cells(col(1), "\t", |c| cfg.advance(c, col(1))),
            [(col(1), '\t', col(3))]
        );
    }

    #[test]
    fn the_end_of_a_piece_is_the_end_of_its_columns() {
        // what the caret and the line break mark use: the column of the end of the text
        let label = "拡張機能を追加して";
        let end = xs(0, label, 7.2).last().map(|g| g.1 + 2.0 * 7.2);
        assert_eq!(
            end,
            Some(XScale::new(7.2, PER_COLUMN).px(width_of_label(label)))
        );
    }

    #[test]
    fn characters_far_outside_the_window_are_left_out() {
        let shown = col(100)..col(160);
        let two = col(2);
        assert!(!overlaps(col(0), two, &shown));
        assert!(!overlaps(col(98), two, &shown));
        assert!(overlaps(col(99), two, &shown));
        assert!(overlaps(col(120), two, &shown));
        assert!(overlaps(col(159), two, &shown));
        assert!(!overlaps(col(160), two, &shown));
    }

    /// The clusters of `label` as the column each starts at, its text and its columns.
    fn cluster_texts(label: &str) -> Vec<(u32, String, u32)> {
        clusters(
            label,
            &glyph_cells(X::ZERO, label, |c| widths().width_of(c)),
        )
        .into_iter()
        .map(|(x, bytes, width)| {
            (
                x.raw() / PER_COLUMN,
                label[bytes].to_string(),
                width.raw() / PER_COLUMN,
            )
        })
        .collect()
    }

    #[test]
    fn a_zwj_emoji_is_one_cluster_at_its_first_column() {
        // man, ZWJ, woman, ZWJ, girl: 2 + 1 + 2 + 1 + 2 columns, then a letter
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let got = cluster_texts(&format!("a{family}b"));
        assert_eq!(
            got,
            [
                (0, "a".to_string(), 1),
                (1, family.to_string(), 8),
                (9, "b".to_string(), 1)
            ]
        );
    }

    #[test]
    fn marks_and_variation_selectors_stay_with_their_character() {
        // e + acute, a heart with VS16, a kanji with an ideographic variation selector, and a
        // thumbs up with a skin tone
        let got = cluster_texts("e\u{301}\u{2764}\u{FE0F}\u{8FBB}\u{E0100}\u{1F44D}\u{1F3FD}x");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        assert_eq!(
            texts,
            [
                "e\u{301}",
                "\u{2764}\u{FE0F}",
                "\u{8FBB}\u{E0100}",
                "\u{1F44D}\u{1F3FD}",
                "x"
            ]
        );
        // the first column of each is where its first character is
        assert_eq!(got[1].0, 2);
    }

    #[test]
    fn a_flag_is_one_cluster_and_the_next_pair_is_another() {
        // JP and US flags, then a lone indicator
        let got = cluster_texts("\u{1F1EF}\u{1F1F5}\u{1F1FA}\u{1F1F8}\u{1F1EF}");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        assert_eq!(
            texts,
            ["\u{1F1EF}\u{1F1F5}", "\u{1F1FA}\u{1F1F8}", "\u{1F1EF}"]
        );
        assert_eq!((got[0].0, got[1].0, got[2].0), (0, 4, 8));
    }

    #[test]
    fn an_indic_conjunct_is_one_cluster() {
        // ksha: ka, virama, ssa; then a space and a letter
        let got = cluster_texts("\u{0915}\u{094D}\u{0937} \u{0915}");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        assert_eq!(texts, ["\u{0915}\u{094D}\u{0937}", " ", "\u{0915}"]);
    }

    #[test]
    fn a_zwj_between_plain_letters_joins_nothing_after_it() {
        let got = cluster_texts("a\u{200D}b");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        // the ZWJ itself is zero width and stays with the letter before it
        assert_eq!(texts, ["a\u{200D}", "b"]);
    }

    #[test]
    fn a_run_of_arabic_or_devanagari_letters_is_one_cluster() {
        // a Devanagari consonant with the vowel sign i, then a space and an Arabic word
        let got = cluster_texts("\u{0915}\u{093F} \u{0645}\u{0631}\u{062D}");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        assert_eq!(texts, ["\u{0915}\u{093F}", " ", "\u{0645}\u{0631}\u{062D}"]);
    }

    #[test]
    fn a_hebrew_word_is_one_cluster_and_numerals_and_punctuation_are_not_joined() {
        let word = cluster_texts("\u{05E9}\u{05DC}\u{05D5}\u{05DD}");
        assert_eq!(word.len(), 1);
        // Arabic-Indic and Devanagari numerals
        let numerals = cluster_texts("\u{0661}\u{0662}\u{0663}\u{0967}\u{0968}");
        assert_eq!(numerals.len(), 5);
        // an Arabic comma between two letters
        let comma = cluster_texts("\u{0645}\u{060C}\u{0645}");
        assert_eq!(comma.len(), 3);
    }

    #[test]
    fn a_zwj_inside_an_arabic_word_does_not_cut_it() {
        // noon, ZWJ, noon: the ZWJ asks for the joining form of the first
        let got = cluster_texts("\u{0646}\u{200D}\u{0646}");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].2, 3);
    }

    #[test]
    fn hangul_jamo_and_prepend_characters_stay_together() {
        // a syllable of conjoining jamo (L, V, T), and an Arabic number sign (Prepend) with the digit
        let got = cluster_texts("\u{1112}\u{1161}\u{11AB}\u{0600}\u{0661}x");
        let texts: Vec<&str> = got.iter().map(|g| g.1.as_str()).collect();
        assert_eq!(texts, ["\u{1112}\u{1161}\u{11AB}", "\u{0600}\u{0661}", "x"]);
    }

    #[test]
    fn latin_letters_are_pieces_of_their_own() {
        let got = cluster_texts("fi");
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn a_conjunct_after_a_virama_outside_the_complex_scripts_is_one_cluster() {
        // Syloti Nagri: ko, hasanta, kho
        let got = cluster_texts("\u{A807}\u{A806}\u{A808}");
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn spaces_and_tabs_are_clusters_of_their_own() {
        let got = cluster_texts("a \tb");
        assert_eq!(got.len(), 4);
    }

    // ---- a proportional font (ADR-0034, stage 4) ----

    /// A font with a narrow `i`, a wide `m` and kana of 115, in the unit of the table.
    fn proportional() -> Widths {
        Widths::table(64, 0, |c| match c {
            'i' => 32,
            'm' => 107,
            'あ'..='ん' => 115,
            _ => 64,
        })
    }

    #[test]
    fn the_mark_of_a_tab_narrower_than_a_column_has_a_glyph() {
        let table = proportional();
        // `mm` ends at 214 of a 256 stop: the tab is 42 X, under a column of 64
        assert_eq!(tab_mark_columns(&table, X::from_raw(42)), 1);
        assert_eq!(tab_mark_columns(&table, X::from_raw(64)), 1);
        assert_eq!(tab_mark_columns(&table, X::from_raw(65)), 2);
        assert_eq!(tab_mark_columns(&table, X::from_raw(256)), 4);
        // the grid has whole columns and is as it was
        let grid = widths();
        assert_eq!(tab_mark_columns(&grid, col(3)), 3);
        assert_eq!(tab_mark_columns(&grid, X::from_raw(3 * 64 + 10)), 3);
    }

    #[test]
    fn characters_of_a_proportional_font_start_where_the_widths_before_them_end() {
        let widths = proportional();
        let cells = glyph_cells(X::ZERO, "imあi", |c| widths.width_of(c));
        let want = [
            (0, 'i', 32),
            (32, 'm', 107),
            (139, 'あ', 115),
            (254, 'i', 32),
        ];
        let got: Vec<(u32, char, u32)> = cells
            .iter()
            .map(|&(x, c, w)| (x.raw(), c, w.raw()))
            .collect();
        assert_eq!(got, want);
        // and as pixels: the half-width letter of 7.2 pixels is 64 X
        let scale = XScale::new(7.2, 64);
        assert_eq!(scale.px(X::from_raw(139)), 139.0 * 7.2 / 64.0);
    }

    #[test]
    fn each_character_of_a_proportional_font_is_a_piece_at_its_own_place() {
        let widths = proportional();
        let label = "mimi";
        let cells = glyph_cells(X::from_raw(64), label, |c| widths.width_of(c));
        let pieces: Vec<(u32, &str, u32)> = clusters(label, &cells)
            .into_iter()
            .map(|(x, bytes, w)| (x.raw(), &label[bytes], w.raw()))
            .collect();
        assert_eq!(
            pieces,
            [
                (64, "m", 107),
                (171, "i", 32),
                (203, "m", 107),
                (310, "i", 32)
            ]
        );
    }

    #[test]
    fn the_shaped_characters_are_kept_by_color_bold_and_underline() {
        let cache = ShapeCache::default();
        let font = gpui::font("Noto Sans JP");
        cache.use_font(&font, 13.0);
        assert!(cache.get("m", (1, false, false)).is_none());
        cache.put("m", (1, false, false), ShapedLine::default());
        assert!(cache.get("m", (1, false, false)).is_some());
        // another color, bold or underline is another line, and so is another text
        assert!(cache.get("m", (2, false, false)).is_none());
        assert!(cache.get("m", (1, true, false)).is_none());
        assert!(cache.get("m", (1, false, true)).is_none());
        assert!(cache.get("i", (1, false, false)).is_none());
        assert_eq!(cache.len(), 1);
        // the same font and size keeps them; another size or font starts again
        cache.use_font(&font, 13.0);
        assert!(cache.get("m", (1, false, false)).is_some());
        cache.use_font(&font, 14.0);
        assert!(cache.get("m", (1, false, false)).is_none());
        assert_eq!(cache.len(), 0);
        cache.put("m", (1, false, false), ShapedLine::default());
        cache.use_font(&gpui::font("Yu Gothic UI"), 14.0);
        assert!(cache.get("m", (1, false, false)).is_none());
    }

    #[test]
    fn the_cache_of_shaped_characters_does_not_grow_without_end() {
        let cache = ShapeCache::default();
        cache.use_font(&gpui::font("Noto Sans JP"), 13.0);
        for n in 0..(SHAPE_CACHE_LIMIT as u32 * 2 + 5) {
            cache.put(&format!("{n}"), (0, false, false), ShapedLine::default());
        }
        assert!(cache.len() <= SHAPE_CACHE_LIMIT);
    }
}

//! The width of the columns of a list, so that no word of a heading goes on in the next line.
//!
//! The columns have the widths of Sakura's dialogs, which are for its short Japanese headings. A heading in another
//! language may take two lines, but GPUI breaks a word that is wider than its column (`Reload` as `Reloa` and `d`).

use gpui::{App, Pixels, Styled, px, relative};
use gpui_component::ActiveTheme as _;

/// The width that a column needs for the widest word of `heading`, in the font of the dialogs.
///
/// It is up to two pixels more than the word. GPUI rounds a column to whole pixels of the screen, so at 125 % or 150 %
/// it may get half a pixel less than it asks for, and a word that is wider by any part of a pixel is broken.
pub(crate) fn widest_word(heading: &str, font_size: Pixels, cx: &App) -> Pixels {
    words(heading)
        .map(|word| line_width(word, font_size, cx))
        .fold(px(0.), Pixels::max)
}

/// The width that `text` needs to stay in one line, in the font of the dialogs, with the same reserve as
/// [`widest_word`].
pub(crate) fn line_width(text: &str, font_size: Pixels, cx: &App) -> Pixels {
    let system = cx.text_system();
    let font = system.resolve_font(&gpui::font(cx.theme().font_family.clone()));
    let widths = text
        .chars()
        .map(|c| system.layout_width(font, font_size, c));
    widths.fold(px(0.), |sum, width| sum + width).ceil() + px(1.)
}

/// The parts of `text` that stay in one line: a line can end at a blank, and at every letter of Japanese, Chinese or
/// Korean.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c != '\u{a0}' && (c.is_whitespace() || c >= '\u{1100}'))
}

/// The width of a column in every row of a list: a share of the list, but never less than the widest word of the
/// heading. The other columns give the room. The rows are laid out one by one, and as they all have the same widths,
/// the columns stay in line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ColumnWidth {
    share: f32,
    least: Pixels,
}

impl ColumnWidth {
    /// `padding` is what a cell has at one side.
    pub(crate) fn new(
        percent: u32,
        heading: &str,
        padding: Pixels,
        font_size: Pixels,
        cx: &App,
    ) -> Self {
        Self {
            share: percent as f32 / 100.,
            least: widest_word(heading, font_size, cx) + padding * 2.,
        }
    }

    pub(crate) fn of<E: Styled>(self, cell: E) -> E {
        cell.w(relative(self.share)).min_w(self.least)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_can_end_at_a_blank_and_at_a_letter_of_the_east() {
        let words = |text| -> Vec<&str> { words(text).filter(|w| !w.is_empty()).collect() };
        assert_eq!(
            words("Recharger à l'exécution"),
            ["Recharger", "à", "l'exécution"]
        );
        assert_eq!(words("N°\u{a0}:"), ["N°\u{a0}:"]);
        assert_eq!(words("実行時に読み込み"), [""; 0]);
        assert_eq!(words("ZIPの名前"), ["ZIP"]);
    }
}

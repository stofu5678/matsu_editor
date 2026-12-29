//! The pages of the common settings, one module each.

pub(super) mod ai;
pub(super) mod backup;
pub(super) mod custom_menu;
pub(super) mod edit;
pub(super) mod file;
pub(super) mod file_name;
pub(super) mod format;
pub(super) mod general;
pub(super) mod keys;
pub(super) mod keyword;
pub(super) mod macros;
pub(super) mod main_menu;
mod menu_text;
pub(super) mod oneliner;
pub(super) mod plugin;
pub(super) mod search;
pub(super) mod status_bar;
pub(super) mod support;
pub(super) mod tab;
pub(super) mod terminal;
pub(super) mod toolbar;
pub(super) mod window;

/// The smallest width of the lists that the pages メインメニュー, ツールバー and カスタムメニュー draw: the tree of the menus
/// has then about 40 pixels for the name of an entry at level 4, after 16 pixels for each level and for the toggle.
/// It is what the English メインメニュー, with the widest buttons between the lists, has in a window of 600 pixels.
/// A page that has no room for this runs out of the window at the right.
const LIST_MIN_WIDTH: gpui::Pixels = gpui::px(130.);

/// The text of a row in the lists that the pages メインメニュー, ツールバー and カスタムメニュー draw. It wraps where the
/// list is narrower; a separator is a line and not a text (`is_line`), so it stays one line and ends at the edge.
fn list_text(text: String, is_line: bool) -> gpui::Div {
    use gpui::prelude::FluentBuilder as _;
    use gpui::{InteractiveElement as _, ParentElement as _, Styled as _};
    gpui::div()
        .min_w_0()
        .when(is_line, |this| {
            this.whitespace_nowrap()
                .overflow_hidden()
                .debug_selector(|| "list-line".into())
        })
        .child(text)
}

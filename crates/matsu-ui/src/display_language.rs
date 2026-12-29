//! The change of the display language while the program runs (ADR-0036, stage 3).
//!
//! OK of the common settings writes the language and makes it the one of the program
//! (`common_settings::apply`), then calls [`language_changed`]. Almost every text is asked for when it is drawn, so
//! drawing the windows again is enough for it. What keeps a text observes [`LanguageChange`] in the context of the
//! entity that keeps it, and makes the text again: the observer ends with the entity (or the window), and nobody has to
//! know the list of the places.
//!
//! These stay as they are, because they tell what happened: a message in the status bar or in a dialog, the lines of the
//! output panel, the log of the AI and the results of a Grep, and a box or a file dialog that is open.

use gpui::{App, Global, SharedString, Window};
use matsu_i18n::Language;

/// The last change of the language. Set only by [`language_changed`]; no change was made as long as it is not there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LanguageChange {
    pub from: Language,
    pub to: Language,
}

impl Global for LanguageChange {}

/// Makes everything that keeps a text take the one of the language of the program. Call it when the settings of the
/// application are those of the new language: the observers read them.
pub(crate) fn language_changed(cx: &mut App, from: Language) {
    let change = LanguageChange {
        from,
        to: matsu_i18n::language(),
    };
    crate::print_setting::prefs::follow_language(cx, change);
    crate::app::refresh_menus(cx);
    cx.set_global(change);
    cx.refresh_windows();
}

/// Gives a window of its own (a dialog) the title in the new language when the language changes. A window with a
/// document needs no call: it sets its title each time it is drawn.
pub(crate) fn keep_title(
    window: &mut Window,
    cx: &mut App,
    title: impl Fn() -> SharedString + 'static,
) {
    window
        .observe_global::<LanguageChange>(cx, move |window, _| window.set_window_title(&title()))
        // It ends with the window.
        .detach();
}

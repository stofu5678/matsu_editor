//! The change of the display language while the program runs (ADR-0036, stage 3).
//!
//! OK of the common settings writes the language and makes it the one of the program
//! (`common_settings::apply`), then calls [`language_changed`]. Almost every text is asked for when it is drawn, so
//! drawing the windows again is enough for it. What keeps a text observes [`LanguageChange`] in the context of the
//! entity that keeps it, and makes the text again, and nobody has to know the list of the places. GPUI keeps an observer
//! of a global after its entity is gone, until the global changes the next time, so the entity holds the [`Subscription`]
//! or has it end with [`until_release`]: an observer is never detached.
//!
//! These stay as they are, because they tell what happened: a message in the status bar or in a dialog, the lines of the
//! output panel, the log of the AI and the results of a Grep, and a box or a file dialog that is open.

use gpui::{
    AnyView, App, AppContext as _, Context, Entity, Global, SharedString, Subscription, Window,
};
use gpui_component::Root;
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
    crate::ui_font::follow_language(cx);
    cx.set_global(change);
    cx.refresh_windows();
}

/// Ends `subscription` when the entity of `cx` is released, for an entity that has no field for it.
pub(crate) fn until_release<T: 'static>(cx: &Context<T>, subscription: Subscription) {
    // GPUI removes the listener itself when it calls it.
    cx.on_release(move |_, _| drop(subscription)).detach();
}

/// Calls `renew` when the language changes, with a window that is open. For the hint of a field: `set_placeholder` asks
/// for a window and does not use it. The window the field was made in may be closed, because a panel goes with its tab
/// to another window; an observer that is bound to the first one (`observe_global_in`) ends there.
pub(crate) fn in_any_window<T: 'static>(
    cx: &mut Context<T>,
    renew: impl Fn(&mut T, &mut Window, &mut Context<T>) + 'static,
) -> Subscription {
    let this = cx.weak_entity();
    App::observe_global::<LanguageChange>(cx, move |cx| {
        cx.windows().into_iter().find_map(|window| {
            let renewed = window.update(cx, |_, window, cx| {
                this.update(cx, |this, cx| renew(this, window, cx))
            });
            renewed.ok()
        });
    })
}

/// The root of a window of its own (a dialog) that shows `view`. It gives the window the title in the new language when
/// the language changes, as long as the window is there. A window with a document sets its title each time it is drawn.
pub(crate) fn titled_root(
    view: impl Into<AnyView>,
    title: impl Fn() -> SharedString + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Root> {
    cx.new(|cx| {
        let subscription = window.observe_global::<LanguageChange>(cx, move |window, _| {
            window.set_window_title(&title())
        });
        until_release(cx, subscription);
        Root::new(view, window, cx)
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{Empty, TestAppContext, WindowOptions};

    use super::*;

    /// A text that is asked of a closure; the closure owns a clone of the `Rc`, so the count tells whether it is gone.
    fn text_of(alive: &Rc<()>) -> impl Fn() -> SharedString + 'static {
        let alive = alive.clone();
        move || {
            let _ = &alive;
            "text".into()
        }
    }

    #[gpui::test]
    fn nothing_is_left_of_the_windows_that_were_closed(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let alive = Rc::new(());
        for _ in 0..5 {
            let title = text_of(&alive);
            let window = cx.update(|app| {
                app.open_window(WindowOptions::default(), |window, cx| {
                    let view = cx.new(|_| Empty);
                    titled_root(view, title, window, cx)
                })
                .unwrap()
            });
            cx.run_until_parked();
            assert_eq!(Rc::strong_count(&alive), 2, "the open window has it");
            window
                .update(cx, |_, window, _| window.remove_window())
                .unwrap();
            cx.run_until_parked();
            assert_eq!(Rc::strong_count(&alive), 1);
        }
    }

    #[gpui::test]
    fn nothing_is_left_of_the_fields_that_are_gone(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let alive = Rc::new(());
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        for _ in 0..5 {
            let hint = text_of(&alive);
            let field = cx.update(|window, app| {
                app.new(|cx| crate::input_select::hinted_field(window, cx, hint))
            });
            cx.run_until_parked();
            assert_eq!(Rc::strong_count(&alive), 2, "the field has it");
            // inside of the update: an entity is released at the end of one
            cx.update(move |_, _| drop(field));
            cx.run_until_parked();
            assert_eq!(Rc::strong_count(&alive), 1);
        }
    }

    #[gpui::test]
    fn a_field_whose_first_window_is_closed_asks_for_its_hint_again(cx: &mut TestAppContext) {
        use matsu_i18n::Language;

        cx.update(gpui_component::init);
        let asked = Rc::new(Cell::new(0));
        let hint = {
            let asked = asked.clone();
            move || {
                asked.set(asked.get() + 1);
                "text".into()
            }
        };
        let first = cx.add_window(|_, _| Empty);
        let _second = cx.add_window(|_, _| Empty);
        let _field = first
            .update(cx, |_, window, app| {
                app.new(|cx| crate::input_select::hinted_field(window, cx, hint))
            })
            .unwrap();
        first
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
        cx.run_until_parked();
        assert_eq!(asked.get(), 1);
        cx.update(|app| {
            app.set_global(LanguageChange {
                from: Language::Japanese,
                to: Language::English,
            })
        });
        cx.run_until_parked();
        assert_eq!(asked.get(), 2);
    }
}

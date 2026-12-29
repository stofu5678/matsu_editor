//! The label of a check box.
//!
//! `Checkbox` of gpui-component 0.7.2 (`checkbox.rs`, `render`) puts its label into a box with a line height of 1.25 that
//! hides what sticks out. The letters of the usual fonts of a user interface are higher than that from the top of the
//! highest to the bottom of the lowest, so the lowest pixel of `g`, `p` and `y` was cut (`Radio` hides nothing). The
//! check boxes of MATSU therefore get their label from here, and not from `Checkbox::label`.

use gpui::{InteractiveElement as _, ParentElement as _, SharedString, Styled as _, div, px};
use gpui_component::checkbox::Checkbox;

/// The room under the last line of the label, in pixels.
const ROOM: f32 = 2.;

pub(crate) trait WholeLabel: Sized {
    /// Gives the check box a visible label that is drawn whole. It is the name for a screen reader too, unless
    /// `accessibility_label` is called after this.
    fn whole_label(self, label: impl Into<SharedString>) -> Self;
}

impl WholeLabel for Checkbox {
    fn whole_label(self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessibility_label(label.clone())
            // The room is taken back outside of the check box: the text and what is around stay where they were.
            .mb(px(-ROOM))
            .child(
                div()
                    .debug_selector(|| "check-label".to_owned())
                    .pb(px(ROOM))
                    .child(label),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, IntoElement, Render, TestAppContext, Window};

    use super::*;

    /// Two columns: a check box with the label of gpui-component and one with ours, each with a line under it.
    struct Columns;

    impl Render for Columns {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let column = |name: &'static str, check: Checkbox| {
                div()
                    .w(px(120.))
                    .flex()
                    .flex_col()
                    .child(check.debug_selector(move || format!("{name}-check")))
                    .child(
                        div()
                            .debug_selector(move || format!("{name}-next"))
                            .h(px(5.)),
                    )
            };
            div()
                .flex()
                .items_start()
                .child(column("plain", Checkbox::new("a").label(TEXT)))
                .child(column("whole", Checkbox::new("b").whole_label(TEXT)))
        }
    }

    /// Wide enough for more than one line.
    const TEXT: &str = "type a page, any page, type a page, any page";

    #[gpui::test]
    fn the_label_has_room_under_it_and_nothing_else_moves(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (_, cx) = cx.add_window_view(|_, _| Columns);
        cx.run_until_parked();
        let mut bounds = |name| cx.debug_bounds(name).expect(name);
        let (plain, whole) = (bounds("plain-check"), bounds("whole-check"));
        let label = bounds("check-label");
        assert!(plain.size.height > px(30.), "more than one line: {plain:?}");
        // what is under the check box is where it was
        assert_eq!(bounds("plain-next").top(), bounds("whole-next").top());
        // the check box hides nothing down to its bottom, which is lower by the room
        assert_eq!(whole.top(), plain.top());
        assert_eq!(whole.bottom(), plain.bottom() + px(ROOM));
        assert_eq!(label.bottom(), whole.bottom());
        assert_eq!(label.top(), whole.top());
    }
}

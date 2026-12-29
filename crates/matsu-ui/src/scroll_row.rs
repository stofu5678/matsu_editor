//! Bringing a row of a scrolling list into view where GPUI's `scroll_to_item` cannot.
//!
//! `ScrollHandle::scroll_to_item` is carried out while the list is laid out, with the place and the size that the list
//! had in the frame before (gpui-pre 0.3.8, `elements/div.rs`: `Div::prepaint` calls `scroll_to_active_item`, and only
//! after it `clamp_scroll_position` writes `bounds` and `overflow`). So a list that is drawn for the first time drops
//! the request, and one whose handle was last used in another place scrolls by the distance of the two places.
//! [`scroll_when_drawn`] asks again once the list has been drawn.

use gpui::{App, Pixels, ScrollHandle, Window};

/// Scrolls the list of `scroll`, which is opened now, to its child `row`: the first frame shows the list, and the one
/// after it the row (the same frame when the row is in view already). A key that chooses another row in the one frame
/// between the two is overruled: `row` is the one of the opening, and the next key brings the chosen row back into view.
pub(crate) fn scroll_when_drawn(scroll: &ScrollHandle, row: usize, window: &Window) {
    scroll.scroll_to_item(row);
    let scroll = scroll.clone();
    when_drawn(window, move |window, _| {
        if show_row(&scroll, row) {
            window.refresh();
        }
    });
}

/// Calls `then` once what is opened now has been drawn.
pub(crate) fn when_drawn(window: &Window, then: impl FnOnce(&mut Window, &mut App) + 'static) {
    // The callbacks of a frame run before it is drawn: the first frame draws after the outer one.
    window.on_next_frame(move |window, _| window.on_next_frame(then));
}

/// Scrolls a part (without padding) as little as it takes to show its child `at`, and returns whether it moved. Unlike
/// `scroll_to_item` it uses only distances inside the part, all of the last frame, so it is right also when what is
/// around the part scrolls in the same frame.
pub(crate) fn show_row(scroll: &ScrollHandle, at: usize) -> bool {
    let (Some(first), Some(row)) = (scroll.bounds_for_item(0), scroll.bounds_for_item(at)) else {
        return false;
    };
    let top = row.top() - first.top();
    show_range(scroll, top, top + row.size.height)
}

/// Scrolls a part as little as it takes to show what is between `top` and `bottom`, two distances from the top of the
/// part when it is not scrolled, and returns whether it moved.
pub(crate) fn show_range(scroll: &ScrollHandle, top: Pixels, bottom: Pixels) -> bool {
    let before = scroll.offset();
    let mut offset = before;
    offset.y = offset
        .y
        .max(-top)
        .min(scroll.bounds().size.height - bottom)
        .max(-top);
    scroll.set_offset(offset);
    offset != before
}

/// Lets the frames of a real window come: a test window draws at once, but calls what waits for a frame only here.
#[cfg(test)]
pub(crate) fn let_frames_pass(cx: &mut gpui::VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[cfg(test)]
mod tests {
    use gpui::prelude::FluentBuilder as _;
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
        StatefulInteractiveElement as _, Styled as _, TestAppContext, VisualTestContext, div, px,
    };

    use super::*;

    /// A list of twenty rows in one of two places, as the drop-down lists of two boxes that share a handle.
    #[derive(Default)]
    struct Lists {
        scroll: ScrollHandle,
        /// How far from the top of the window the open list is.
        open: Option<f32>,
    }

    impl Render for Lists {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().when_some(self.open, |this, top| {
                this.child(
                    div()
                        .id("list")
                        .debug_selector(|| "list".to_owned())
                        .mt(px(top))
                        .w(px(100.))
                        .h(px(80.))
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .children((0..20).map(|row| {
                            div()
                                .debug_selector(move || format!("row-{row}"))
                                .h(px(20.))
                        })),
                )
            })
        }
    }

    fn assert_in_view(cx: &mut VisualTestContext, row: &'static str) {
        let list = cx.debug_bounds("list").expect("the list");
        let row = cx.debug_bounds(row).expect("the row");
        assert!(
            row.top() >= list.top() && row.bottom() <= list.bottom(),
            "{row:?} in {list:?}"
        );
    }

    #[gpui::test]
    fn the_row_is_in_view_from_the_first_time_the_list_is_open(cx: &mut TestAppContext) {
        let (lists, cx) = cx.add_window_view(|_, _| Lists::default());
        // the second list is lower than the first and uses its handle, and the third is higher
        for (top, row, name) in [(10., 12, "row-12"), (300., 5, "row-5"), (10., 9, "row-9")] {
            lists.update_in(cx, |lists, window, cx| {
                lists.open = Some(top);
                scroll_when_drawn(&lists.scroll, row, window);
                cx.notify();
            });
            cx.run_until_parked();
            let_frames_pass(cx);
            assert_in_view(cx, name);
            lists.update(cx, |lists, cx| {
                lists.open = None;
                cx.notify();
            });
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn a_key_that_comes_before_the_frame_wins(cx: &mut TestAppContext) {
        let (lists, cx) = cx.add_window_view(|_, _| Lists::default());
        lists.update_in(cx, |lists, window, cx| {
            lists.open = Some(10.);
            scroll_when_drawn(&lists.scroll, 12, window);
            cx.notify();
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        // the list is drawn, and a key chooses another row before the second frame
        lists.update_in(cx, |lists, window, cx| {
            lists.scroll.scroll_to_item(19);
            window.simulate_next_frame(cx);
            cx.notify();
        });
        cx.run_until_parked();
        assert_in_view(cx, "row-19");
    }
}

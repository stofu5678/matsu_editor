//! The texts of the pages wrap where they are wider than their place, in both dialogs: nothing on a
//! page is wider than the page, in Japanese, in English and with labels longer than any of ours (German
//! and French are longer than English).
//!
//! The widths are those of GPUI's test text system, where every letter is 0.6 em wide: more than a
//! Latin letter usually is, less than a Japanese one.

use gpui::{AnyWindowHandle, Bounds, Entity, Pixels, TestAppContext, px, size};
use matsu_i18n::Language;

use super::dialog::CommonSettingsDialog;
use super::label::{Choices, Label};
use super::model::{Control, Item, Kind, Values, drawn_controls, parse_label};
use super::tests::{run, setup, visual};
use super::{Page, current_dialog, dialog_window};
use crate::type_settings;

/// A window that is wide enough for the buttons too, which do not wrap: the Latin letters of the tests are
/// wider than those on the screen.
const WIDE: Pixels = px(900.);

/// About twice the longest English label.
const LONG: &str = "Keep the documents that have not been saved yet and restore them exactly as they \
                    were, with their cursors, at the next start of the program(K)";

/// Which texts a page shows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Texts {
    Japanese,
    English,
    /// As far as it is translated.
    Chinese,
    /// [`LONG`] for every text but the ones on buttons, which do not wrap.
    Long,
}

/// Gives the items other texts. The process stays in Japanese (`matsu_i18n::set_language`), so the texts
/// are put in; what a page draws with its own code (`Item::Custom`) keeps its Japanese texts.
struct Relabel {
    texts: Texts,
    /// Makes the long texts different from each other: the tests find a text by what it says.
    count: usize,
}

impl Relabel {
    /// The language that the texts are from; English for the labels that [`Texts::Long`] leaves short.
    fn language(&self) -> Language {
        match self.texts {
            Texts::Japanese => Language::Japanese,
            Texts::English | Texts::Long => Language::English,
            Texts::Chinese => Language::SimplifiedChinese,
        }
    }

    fn translate(&self, label: &mut Label) {
        if let Label::Key(key) = *label {
            *label = Label::Name(key.text_for(self.language()));
        }
    }

    fn label(&mut self, label: &mut Label) {
        match self.texts {
            Texts::Japanese => {}
            Texts::English | Texts::Chinese => self.translate(label),
            // a text that is not there stays so
            Texts::Long if label.text().is_empty() => {}
            Texts::Long => {
                self.count += 1;
                *label = Label::Name(format!("{} {LONG}", self.count).leak());
            }
        }
    }

    fn items(&mut self, items: &mut [Item]) {
        for item in items {
            match item {
                Item::Control(control) => {
                    if let Kind::Choice {
                        options: options @ Choices::Keys(_),
                    } = &mut control.kind
                        && self.texts != Texts::Japanese
                    {
                        let translated: Vec<(&'static str, i32)> = options
                            .iter()
                            .map(|(mut label, value)| {
                                self.translate(&mut label);
                                (label.text(), value)
                            })
                            .collect();
                        *options = Choices::Names(translated.leak());
                    }
                    match control.kind {
                        Kind::Button { .. } if self.texts == Texts::Long => {
                            self.translate(&mut control.label);
                        }
                        _ => self.label(&mut control.label),
                    }
                }
                Item::Group(title, inner) => {
                    self.label(title);
                    self.items(inner);
                }
                Item::Columns(columns) => columns.iter_mut().for_each(|c| self.items(c)),
                Item::Row(inner) => self.items(inner),
                Item::Label(text) => self.label(text),
                Item::Custom(_) | Item::Hidden(_) => {}
            }
        }
    }
}

/// The two lists that three pages draw with their own code.
const LISTS: [(Page, [&str; 2]); 3] = [
    (Page::MainMenu, ["mainmenu-functions", "mainmenu-tree"]),
    (Page::Toolbar, ["toolbar-functions", "toolbar-buttons"]),
    (Page::CustomMenu, ["custmenu-functions", "custmenu-items"]),
];

/// The names (`debug_selector`) of what the dialog draws for the items.
fn names(items: &[Item]) -> Vec<String> {
    fn texts(items: &[Item], out: &mut Vec<String>) {
        let shown = |label: &Label| parse_label(label.text()).0;
        for item in items {
            match item {
                Item::Group(title, inner) => {
                    out.push(format!("cs-group-{}", shown(title)));
                    out.push(format!("cs-text-{}", shown(title)));
                    texts(inner, out);
                }
                Item::Columns(columns) => columns.iter().for_each(|c| texts(c, out)),
                Item::Row(inner) => texts(inner, out),
                Item::Label(text) => out.push(format!("cs-text-{}", shown(text))),
                // the labels of the other kinds are inside a component: the place says how wide they are
                Item::Control(control)
                    if !matches!(control.kind, Kind::Check | Kind::Button { .. }) =>
                {
                    let label = shown(&control.label);
                    if !label.is_empty() {
                        out.push(format!("cs-text-{label}"));
                    }
                }
                Item::Control(_) | Item::Custom(_) | Item::Hidden(_) => {}
            }
        }
    }
    let mut out: Vec<String> = drawn_controls(items)
        .iter()
        .map(|control| {
            let (id, value) = control.element_id();
            format!("cs-place-{id}-{value}")
        })
        .collect();
    texts(items, &mut out);
    out
}

/// The names of the buttons that the dialog draws for a control: the choices of a list, or the push button.
fn buttons(cx: &mut TestAppContext, control: &Control, values: &Values) -> Vec<String> {
    let numbers: Vec<i32> = match control.kind {
        Kind::Choice { options } => options.values().collect(),
        Kind::Dynamic { options } => {
            let now = values.int(control.id);
            cx.update(|app| options(app, now).into_iter().map(|(_, n)| n).collect())
        }
        Kind::Button { .. } => vec![0],
        _ => Vec::new(),
    };
    let id = control.id;
    numbers
        .iter()
        .map(|n| format!("cs-button-{id}-{n}"))
        .collect()
}

/// The place that an item takes on the page, with the texts in it.
fn extent(cx: &mut TestAppContext, window: AnyWindowHandle, item: &Item) -> Option<Bounds<Pixels>> {
    names(std::slice::from_ref(item))
        .iter()
        .map(|name| bounds(cx, window, name))
        .reduce(|a, b| a.union(&b))
}

/// Adds the items that start above the end of the item before them.
fn overlaps(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    items: &[Item],
    found: &mut Vec<String>,
) {
    let mut end = px(0.);
    for item in items {
        if let Some(place) = extent(cx, window, item) {
            if place.top() < end - px(0.5) {
                let name = names(std::slice::from_ref(item)).remove(0);
                found.push(format!("{name} starts at {} above {end}", place.top()));
            }
            end = place.bottom();
        }
        match item {
            Item::Group(_, inner) => overlaps(cx, window, inner, found),
            Item::Columns(columns) => {
                for column in columns {
                    overlaps(cx, window, column, found);
                }
            }
            // the items of a row are beside each other
            Item::Row(_)
            | Item::Control(_)
            | Item::Label(_)
            | Item::Custom(_)
            | Item::Hidden(_) => {}
        }
    }
}

/// Looks whether the items are inside of their frame, which goes from `left` to `right`: the page, the
/// column or the group box that they are in.
struct Frames<'a> {
    window: AnyWindowHandle,
    values: &'a Values,
    /// Look at the buttons too. They do not wrap, so a long one needs a window that is wide enough.
    buttons: bool,
    wrong: Vec<String>,
}

impl Frames<'_> {
    fn look(&mut self, cx: &mut TestAppContext, items: &[Item], left: Pixels, right: Pixels) {
        for item in items {
            let mut inside = names(std::slice::from_ref(item));
            if self.buttons {
                for control in drawn_controls(std::slice::from_ref(item)) {
                    inside.extend(buttons(cx, &control, self.values));
                }
            }
            for name in inside {
                let over = bounds(cx, self.window, &name).right() - right;
                if over > px(0.5) {
                    self.wrong.push(format!("{name} is outside by {over}"));
                }
            }
            match item {
                Item::Group(title, inner) => {
                    let name = format!("cs-group-{}", parse_label(title.text()).0);
                    let group = bounds(cx, self.window, &name);
                    // the border and `p_2`
                    let edge = px(9.);
                    self.look(cx, inner, group.left() + edge, group.right() - edge);
                }
                Item::Columns(columns) => {
                    // equal parts, with `gap_3` between them
                    let count = columns.len() as f32;
                    let width = (right - left - px(12.) * (count - 1.)) / count;
                    let mut start = left;
                    for column in columns {
                        self.look(cx, column, start, start + width);
                        start += width + px(12.);
                    }
                }
                _ => {}
            }
        }
    }
}

fn bounds(cx: &mut TestAppContext, window: AnyWindowHandle, name: &str) -> Bounds<Pixels> {
    // GPUI asks for a name that lives as long as the program
    visual(cx, window)
        .debug_bounds(name.to_owned().leak())
        .unwrap_or_else(|| panic!("{name} is not drawn"))
}

/// Shows every page with `texts` in a window of `width` and gives what is outside of its page, with how
/// far it is, and what is over something else.
fn misplaced(
    cx: &mut TestAppContext,
    (dialog, window): &(Entity<CommonSettingsDialog>, AnyWindowHandle),
    texts: Texts,
    width: Pixels,
) -> Vec<String> {
    let pages = dialog.update(cx, |dialog, _| {
        let mut relabel = Relabel { texts, count: 0 };
        for page in dialog.pages_mut() {
            if let Some(items) = page.items.as_deref_mut() {
                relabel.items(items);
            }
        }
        dialog.pages_mut().len()
    });
    visual(cx, *window).simulate_resize(size(width, px(620.)));
    let mut found = Vec::new();
    for page in 0..pages {
        dialog.update(cx, |dialog, cx| dialog.select_index(page, cx));
        cx.run_until_parked();
        // the items are taken out of the dialog while they are looked at
        let items = dialog.update(cx, |dialog, _| dialog.pages_mut()[page].items.take());
        let Some(items) = items else { continue };
        // the page inside the margin of 12 pixels (`p_3`)
        let body = bounds(cx, *window, "cs-body");
        let (left, right) = (body.left() + px(12.), body.right() - px(12.));
        let values = dialog.read_with(cx, |dialog, _| dialog.values().clone());
        let mut frames = Frames {
            window: *window,
            values: &values,
            buttons: texts != Texts::Long && width >= WIDE,
            wrong: Vec::new(),
        };
        frames.look(cx, &items, left, right);
        let mut wrong = frames.wrong;
        if !dialog.read_with(cx, |dialog, _| dialog.is_type_sheet()) {
            for (_, lists) in LISTS.iter().filter(|(p, _)| p.index() == page) {
                for name in lists {
                    let over = bounds(cx, *window, name).right() - right;
                    if over > px(0.5) {
                        wrong.push(format!("{name} is outside by {over}"));
                    }
                }
            }
        }
        // only the long texts are all different, so that each is found where it is
        if texts == Texts::Long {
            overlaps(cx, *window, &items, &mut wrong);
        }
        found.extend(
            wrong
                .iter()
                .map(|what| format!("{texts:?} {width}: page {page}: {what}")),
        );
        dialog.update(cx, |dialog, _| {
            dialog.pages_mut()[page].items = Some(items);
        });
    }
    found
}

/// Every page with each of the texts, in the width that the window opens with, a smaller and a larger one. The texts
/// that are put in do not know their keys any more, so a language comes after another one only in a new window.
fn assert_everything_is_in_its_place(
    cx: &mut TestAppContext,
    sheet: &(Entity<CommonSettingsDialog>, AnyWindowHandle),
    texts: &[Texts],
) {
    let mut found = Vec::new();
    for &texts in texts {
        for width in [px(800.), px(600.), WIDE] {
            found.extend(misplaced(cx, sheet, texts, width));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The buttons and the choices keep English under the long texts.
const JAPANESE_ENGLISH_AND_LONG: [Texts; 3] = [Texts::Japanese, Texts::English, Texts::Long];

fn common(cx: &mut TestAppContext) -> (Entity<CommonSettingsDialog>, AnyWindowHandle) {
    cx.update(|app| (current_dialog(app).unwrap(), dialog_window(app).unwrap()))
}

fn types(cx: &mut TestAppContext) -> (Entity<CommonSettingsDialog>, AnyWindowHandle) {
    cx.update(|app| {
        (
            type_settings::current_dialog(app).unwrap(),
            type_settings::dialog_window(app).unwrap(),
        )
    })
}

fn assert_the_common_settings_are_in_place(cx: &mut TestAppContext, texts: &[Texts]) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_GENERAL");
    let sheet = common(cx);
    assert_everything_is_in_its_place(cx, &sheet, texts);
}

fn assert_the_type_settings_are_in_place(cx: &mut TestAppContext, texts: &[Texts]) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_TYPE_SCREEN");
    let sheet = types(cx);
    assert_everything_is_in_its_place(cx, &sheet, texts);
}

#[gpui::test]
fn nothing_on_the_pages_of_the_common_settings_is_wider_than_the_page(cx: &mut TestAppContext) {
    assert_the_common_settings_are_in_place(cx, &JAPANESE_ENGLISH_AND_LONG);
}

#[gpui::test]
fn nothing_on_the_pages_of_the_common_settings_is_wider_in_chinese(cx: &mut TestAppContext) {
    assert_the_common_settings_are_in_place(cx, &[Texts::Chinese]);
}

#[gpui::test]
fn nothing_on_the_pages_of_the_type_settings_is_wider_than_the_page(cx: &mut TestAppContext) {
    assert_the_type_settings_are_in_place(cx, &JAPANESE_ENGLISH_AND_LONG);
}

#[gpui::test]
fn nothing_on_the_pages_of_the_type_settings_is_wider_in_chinese(cx: &mut TestAppContext) {
    assert_the_type_settings_are_in_place(cx, &[Texts::Chinese]);
}

/// The note under the code pages made its group wider than the window, so that the end of the note, the
/// buttons at the right and the group beside it could not be seen.
#[gpui::test]
fn the_code_pages_of_the_type_settings_fit_in_the_window_in_japanese(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_TYPE_WINDOW");
    let window = cx.update(|app| type_settings::dialog_window(app)).unwrap();
    visual(cx, window).simulate_resize(size(px(800.), px(620.)));
    cx.run_until_parked();
    let group = bounds(cx, window, "cs-group-デフォルトの文字コード");
    let body = bounds(cx, window, "cs-body");
    assert!(group.right() <= body.right() - px(12.), "{group:?}");
    let code_pages = cx.update(|app| {
        let dialog = type_settings::current_dialog(app).unwrap().read(app);
        dialog
            .page_controls()
            .into_iter()
            .find(|c| c.id == "code_page_number")
            .unwrap()
    });
    let code_pages = buttons(cx, &code_pages, &Values::default());
    assert!(code_pages.len() > 30);
    for name in code_pages {
        let button = bounds(cx, window, &name);
        assert!(
            button.right() <= group.right() - px(9.),
            "{name}: {button:?}"
        );
    }
    let ime = bounds(cx, window, "cs-group-起動時のIME (日本語入力変換)");
    assert!(ime.right() <= body.right() - px(12.), "{ime:?}");
    assert!(ime.top() >= group.bottom(), "{ime:?}");
}

/// The buttons that choose a category or a menu, above the lists that three pages draw with their own code: in a
/// narrow window they go under their labels, and are cut only where the whole line is too short for them.
#[gpui::test]
fn the_choosers_above_the_lists_stay_in_their_place(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_GENERAL");
    let (dialog, window) = common(cx);
    // the button, and what it has to stay in: the list under it (beside which other buttons are) or the page
    for (page, chooser, list) in [
        (Page::Toolbar, "toolbar-kind", Some("toolbar-functions")),
        (Page::MainMenu, "mainmenu-kind", None),
        (Page::MainMenu, "mainmenu-parentheses", None),
        (Page::CustomMenu, "custmenu-kind", None),
        (Page::CustomMenu, "custmenu-menu", None),
    ] {
        dialog.update(cx, |dialog, cx| dialog.select_page(page, cx));
        let mut widest = px(0.);
        for width in [px(800.), px(600.), px(420.)] {
            visual(cx, window).simulate_resize(size(width, px(620.)));
            cx.run_until_parked();
            let body = bounds(cx, window, "cs-body");
            let (left, right) = match list {
                Some(list) => {
                    let list = bounds(cx, window, list);
                    (list.left(), list.right())
                }
                None => (body.left() + px(12.), body.right() - px(12.)),
            };
            let place = bounds(cx, window, chooser);
            assert!(
                place.right() <= right + px(0.5),
                "{chooser} at {width}: {place:?} is outside of {right}"
            );
            widest = widest.max(place.size.width);
            let wanted = widest.min(right - left);
            assert!(
                (place.size.width - wanted).abs() < px(1.),
                "{chooser} at {width}: {place:?} is not {wanted} wide"
            );
        }
    }
}

/// Presses the button `id` of the page that is shown.
fn press(
    cx: &mut TestAppContext,
    dialog: &Entity<CommonSettingsDialog>,
    window: AnyWindowHandle,
    id: &str,
) {
    let controls = dialog.read_with(cx, |dialog, _| dialog.page_controls());
    let control = controls.iter().find(|c| c.id == id);
    let Some(Kind::Button { run }) = control.map(|c| c.kind) else {
        panic!("{id} is not a button of the page");
    };
    window
        .update(cx, |_, window, cx| {
            dialog.update(cx, |dialog, cx| run(dialog, window, cx));
        })
        .unwrap();
    cx.run_until_parked();
}

/// The lists that three pages draw with their own code get narrower with the window, but not so narrow that
/// nothing is left for the names in the tree of the menus.
#[gpui::test]
fn the_lists_keep_a_smallest_width(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_GENERAL");
    let (dialog, window) = common(cx);
    // `LIST_MIN_WIDTH`
    let smallest = px(130.);
    for (page, lists) in LISTS {
        dialog.update(cx, |dialog, cx| dialog.select_page(page, cx));
        visual(cx, window).simulate_resize(size(px(600.), px(620.)));
        cx.run_until_parked();
        let right = bounds(cx, window, "cs-body").right() - px(12.);
        for name in lists {
            let list = bounds(cx, window, name);
            assert!(list.right() <= right + px(0.5), "{name}: {list:?}");
            assert!(list.size.width >= smallest, "{name}: {list:?}");
        }
        visual(cx, window).simulate_resize(size(px(420.), px(620.)));
        cx.run_until_parked();
        for name in lists {
            let width = bounds(cx, window, name).size.width;
            assert!((width - smallest).abs() < px(0.5), "{name}: {width}");
        }
    }

    dialog.update(cx, |dialog, cx| dialog.select_page(Page::MainMenu, cx));
    cx.run_until_parked();
    // each new menu is put into the one before it, which is selected
    for _ in 0..5 {
        press(cx, &dialog, window, "mainmenu_node");
    }
    let name = bounds(cx, window, "mainmenu-name-level-4");
    let tree = bounds(cx, window, "mainmenu-tree");
    assert!(name.right() <= tree.right(), "{name:?} {tree:?}");
    // without the space at both sides of the name (`px_1`)
    let place = name.size.width - px(8.);
    assert!(place > px(35.), "{name:?}");
}

/// A separator in the lists is a line and not a text: it ends at the edge of a narrow list, and its row is not
/// higher.
#[gpui::test]
fn a_separator_in_the_lists_stays_one_line(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_GENERAL");
    let (dialog, window) = common(cx);
    for (page, list) in [
        (Page::Toolbar, "toolbar-buttons"),
        (Page::CustomMenu, "custmenu-items"),
        (Page::MainMenu, "mainmenu-tree"),
    ] {
        dialog.update(cx, |dialog, cx| dialog.select_page(page, cx));
        if page == Page::MainMenu {
            // the separators are in the menus, which are closed at first
            press(cx, &dialog, window, "mainmenu_expand");
        }
        let mut one_line = None;
        for width in [px(800.), px(600.), px(420.)] {
            visual(cx, window).simulate_resize(size(width, px(620.)));
            cx.run_until_parked();
            let line = bounds(cx, window, "list-line");
            let list = bounds(cx, window, list);
            let height = *one_line.get_or_insert(line.size.height);
            // the rows of the lists are 22 pixels high (`ROW_HEIGHT`)
            assert!(height <= px(22.), "{page:?}: {line:?}");
            assert_eq!(line.size.height, height, "{page:?} at {width}");
            assert!(
                line.right() <= list.right(),
                "{page:?} at {width}: {line:?}"
            );
        }
    }
}

#[gpui::test]
fn a_long_label_takes_more_lines_and_the_columns_stay_equal(cx: &mut TestAppContext) {
    let (_ini, handle) = setup(cx, "");
    run(cx, handle, "F_OPTION_EDIT");
    let sheet = common(cx);
    // a radio button and a check box of the page 編集, and a check box of the page ファイル
    let places = [
        (Page::Edit, "cs-place-open_dialog_dir-0"),
        (Page::Edit, "cs-place-add_crlf_when_copy-0"),
        (Page::File, "cs-place-keep_unsaved-0"),
    ];
    let heights = |cx: &mut TestAppContext| {
        places.map(|(page, name)| {
            sheet.0.update(cx, |d, cx| d.select_page(page, cx));
            cx.run_until_parked();
            bounds(cx, sheet.1, name).size.height
        })
    };
    let one_line = heights(cx);
    misplaced(cx, &sheet, Texts::Long, px(800.));
    for (at, (long, one)) in heights(cx).into_iter().zip(one_line).enumerate() {
        assert!(long > one * 2., "{:?}: {long} after {one}", places[at]);
    }
    // the page ファイル is shown: its first two groups are the two columns
    let groups = sheet.0.update(cx, |dialog, _| {
        let items = dialog.pages_mut()[Page::File.index()].items.as_deref();
        let Some([Item::Columns(columns), ..]) = items else {
            panic!("the page starts with the columns");
        };
        columns
            .iter()
            .map(|column| match column.as_slice() {
                [Item::Group(title, _)] => format!("cs-group-{}", title.text()),
                _ => panic!("a column is one group"),
            })
            .collect::<Vec<_>>()
    });
    let widths: Vec<Pixels> = groups
        .iter()
        .map(|name| bounds(cx, sheet.1, name).size.width)
        .collect();
    assert_eq!(widths.len(), 2);
    assert!((widths[0] - widths[1]).abs() < px(1.), "{widths:?}");
}

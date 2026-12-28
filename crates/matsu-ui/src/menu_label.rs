//! The label of a menu item: the text it shows, and which character of the text is its access key.
//!
//! Sakura writes `&` before the key (`CKeyBind::MakeMenuLabel`, `sakura_core/func/CKeyBind.cpp`), and
//! Windows, or `CMenuDrawer::GetAccelCharFromLabel` (`sakura_core/uiparts/CMenuDrawer.cpp`), reads it back
//! from there. The menu model ([`crate::menu`]) holds a [`MenuLabel`]. An item of GPUI has nothing but a
//! name, so while an item is one of GPUI's the name carries the key the way Sakura's does: with a mark
//! before it ([`MenuLabel::marked`]). [`key_in`] reads the key of such a name, and [`shown`] takes the mark
//! off where the name is drawn, measured, read aloud or given to the system.
//!
//! The mark is not `&` but [`MARK`], a character that no text has. With `&`, each name that comes from
//! outside (a file `R&D.txt`, a macro, a plugin) would have to be escaped, and a name that was forgotten
//! would get a wrong key; and an item could not have the key `&`, which Sakura allows.

use gpui::{Menu, MenuItem, SharedString};

use crate::a11y::hint_position;

/// Stands before the access key in the name of a GPUI menu item. A noncharacter of Unicode: "intended for
/// internal use" and never in a text to exchange. One in a name from outside is dropped.
const MARK: char = '\u{FDD0}';

/// What stands between the label of an item and its shortcut (Sakura puts a tab there; a GPUI menu has no
/// columns).
pub(crate) const BEFORE_SHORTCUT: &str = "    ";

/// The text of a menu item and its access key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuLabel {
    text: String,
    /// Where in `text` the access key is, in bytes: at the start of a character.
    key_at: Option<usize>,
}

impl MenuLabel {
    /// A label without an access key, whatever the text looks like: the name of a macro, a plugin, ...
    pub fn plain(text: impl Into<String>) -> Self {
        let mut text = text.into();
        text.retain(|c| c != MARK);
        Self { text, key_at: None }
    }

    /// A label that starts with its access key, as those of the recent files and the windows do (`1 name`,
    /// which Sakura writes `&1 name`: `CFileNameManager::GetMenuFullLabel`).
    pub(crate) fn starting_with_key(text: impl Into<String>) -> Self {
        Self {
            key_at: Some(0),
            ..Self::plain(text)
        }
    }

    /// The label Sakura shows for `name` with the access key `key` (`CKeyBind::MakeMenuLabel`).
    /// `parentheses` is the setting `bKeyParentheses` of the main menu.
    ///
    /// * Without `parentheses`, a name that has the key (or its lower case) as a letter is the label, and
    ///   the first such letter is the key.
    /// * A name that ends in the mark `(K)` of this key already shows it: `開く(O)` stays. Other brackets are
    ///   part of the name: `入力改行コード指定(CRLF)` becomes `入力改行コード指定(CRLF)(C)`. Sakura takes any `(`
    ///   followed by the key and underlines the letter there (`(&CRLF)`), which a GPUI menu cannot show.
    /// * A name that ends in `...` gets the key before the dots: `開く...` becomes `開く(O)...`.
    /// * Otherwise `(K)` goes at the end.
    ///
    /// `&&` in the name is a literal `&` (the string table's escape).
    pub fn with_key(name: &str, key: Option<char>, parentheses: bool) -> Self {
        let mut label = Self::plain(name.replace("&&", "&"));
        let Some(key) = key else {
            return label;
        };
        let text = &mut label.text;
        if !parentheses
            && let Some(at) = text.find(key).or_else(|| {
                // The lower case of `İ` is `i` and a combining dot, which are other keys.
                let mut lower = key.to_lowercase().filter(|&c| fold(c) == fold(key));
                lower.find_map(|c| text.find(c))
            })
        {
            label.key_at = Some(at);
            return label;
        }
        let stem = text.strip_suffix("...").unwrap_or(text);
        let mark = format!("({key})");
        let has_mark = stem
            .to_ascii_uppercase()
            .ends_with(&mark.to_ascii_uppercase());
        let open = stem.len() - if has_mark { mark.len() } else { 0 };
        if !has_mark {
            text.insert_str(open, &mark);
        }
        label.key_at = Some(open + 1);
        label
    }

    /// The label that a text of MATSU's own language files writes: the key is after `&` (`(&NEL)`), or it is
    /// the letter or digit in the brackets at the end (`閉じる(C)`, `設定(T)...`).
    pub(crate) fn written(text: &str) -> Self {
        let ampersand = text
            .find('&')
            .filter(|at| !matches!(text[at + 1..].chars().next(), None | Some('&')));
        match ampersand {
            Some(at) => Self {
                key_at: Some(at),
                ..Self::plain(format!("{}{}", &text[..at], &text[at + 1..]))
            },
            None => Self {
                key_at: hint_position(text),
                ..Self::plain(text)
            },
        }
    }

    /// The text as it is shown.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The access key, in the case that [`fold`] gives.
    #[cfg(test)]
    pub(crate) fn key(&self) -> Option<char> {
        key_in(&self.marked())
    }

    /// The text with the mark before the access key: the name of a GPUI menu item.
    pub(crate) fn marked(&self) -> String {
        let mut name = self.text.clone();
        if let Some(at) = self.key_at {
            name.insert(at, MARK);
        }
        name
    }
}

/// The access key of a [marked](MenuLabel::marked) name, in the case that [`fold`] gives.
pub(crate) fn key_in(name: &str) -> Option<char> {
    let (_, from_key) = name.split_once(MARK)?;
    from_key.chars().next().map(fold)
}

/// A [marked](MenuLabel::marked) name as it is shown.
pub(crate) fn shown(name: &str) -> String {
    name.replace(MARK, "")
}

/// A character as the access keys are compared: a letter counts without regard to case (`towupper` in
/// `CMenuDrawer::OnMenuChar`).
pub(crate) fn fold(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(one), None) => one,
        // `ß` has no upper case of one character.
        _ => c,
    }
}

/// The menu `menu`, whose names are texts of MATSU's language files ([`MenuLabel::written`]), a shortcut after
/// them or not, with marked names.
pub(crate) fn mark_written(menu: Menu) -> Menu {
    renamed(menu, &|name| match name.rsplit_once(BEFORE_SHORTCUT) {
        Some((label, shortcut)) => MenuLabel::written(label).marked() + BEFORE_SHORTCUT + shortcut,
        None => MenuLabel::written(name).marked(),
    })
}

/// The menu `menu` without the marks, for the system (macOS draws its menu bar from these names).
pub(crate) fn for_system(menu: Menu) -> Menu {
    renamed(menu, &shown)
}

/// `menu` with `rename` applied to its name and those in it.
fn renamed(menu: Menu, rename: &dyn Fn(&str) -> String) -> Menu {
    let new = |name: &SharedString| SharedString::from(rename(name));
    Menu {
        name: new(&menu.name),
        items: menu
            .items
            .into_iter()
            .map(|item| match item {
                MenuItem::Submenu(menu) => MenuItem::Submenu(renamed(menu, rename)),
                MenuItem::Action {
                    name,
                    action,
                    os_action,
                    checked,
                    disabled,
                } => MenuItem::Action {
                    name: new(&name),
                    action,
                    os_action,
                    checked,
                    disabled,
                },
                item @ (MenuItem::Separator | MenuItem::SystemMenu(_)) => item,
            })
            .collect(),
        disabled: menu.disabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is shown, and the key.
    fn parts(label: &MenuLabel) -> (&str, Option<char>) {
        (label.text(), label.key())
    }

    fn with_key(name: &str, key: char, parentheses: bool) -> (String, Option<char>) {
        let label = MenuLabel::with_key(name, Some(key), parentheses);
        (label.text().to_owned(), label.key())
    }

    // The expectations are the branches of `CKeyBind::MakeMenuLabel`.
    #[test]
    fn the_key_goes_after_the_name_in_brackets() {
        let label = |name, key| with_key(name, key, true);
        assert_eq!(label("新規作成", 'N'), ("新規作成(N)".into(), Some('N')));
        assert_eq!(label("開く...", 'O'), ("開く(O)...".into(), Some('O')));
        assert_eq!(label("開く(O)...", 'O'), ("開く(O)...".into(), Some('O')));
        assert_eq!(label("A && B", 'B'), ("A & B(B)".into(), Some('B')));
        assert_eq!(label("指定(@)...", '@'), ("指定(@)...".into(), Some('@')));
        // a character that is written for an ampersand elsewhere
        assert_eq!(label("R&&D", '&'), ("R&D(&)".into(), Some('&')));
        let none = MenuLabel::with_key("UTF-8", None, true);
        assert_eq!(parts(&none), ("UTF-8", None));
    }

    #[test]
    fn brackets_that_are_not_the_mark_of_the_key_are_part_of_the_name() {
        let label = |name| with_key(name, 'C', true).0;
        assert_eq!(label("指定(CRLF)"), "指定(CRLF)(C)");
        assert_eq!(label("List(Cmd)..."), "List(Cmd)(C)...");
        assert_eq!(label("(Sel.)Cursor"), "(Sel.)Cursor(C)");
        assert_eq!(label("指定(D)"), "指定(D)(C)");
        // the mark in the other case is the same key
        assert_eq!(
            with_key("指定(c)", 'C', true),
            ("指定(c)".into(), Some('C'))
        );
    }

    #[test]
    fn without_the_setting_a_letter_of_the_name_is_the_key() {
        let label = |name, key| with_key(name, key, false);
        assert_eq!(label("Save", 'S'), ("Save".into(), Some('S')));
        assert_eq!(label("Save", 'A'), ("Save".into(), Some('A')));
        // The key itself, or its lower case, must be in the name (`wcschr` twice in `MakeMenuLabel`).
        assert_eq!(label("Save", 's'), ("Save(s)".into(), Some('S')));
        assert_eq!(label("新規作成", 'N'), ("新規作成(N)".into(), Some('N')));
        assert_eq!(label("開く(O)...", 'O'), ("開く(O)...".into(), Some('O')));
        assert_eq!(label("UTF-8", '-'), ("UTF-8".into(), Some('-')));
        assert_eq!(label("R&&D", '&'), ("R&D".into(), Some('&')));
        // `i` is not the key `İ`, though the lower case of `İ` starts with it.
        assert_eq!(label("File", 'İ'), ("File(İ)".into(), Some('İ')));
        assert_eq!(label("été", 'É'), ("été".into(), Some('É')));
        // the first one is marked, the capital before the small letter
        let first = MenuLabel::with_key("Replace All", Some('A'), false);
        assert_eq!(first.marked(), format!("Replace {MARK}All"));
        let first = MenuLabel::with_key("Paste a tab", Some('A'), false);
        assert_eq!(first.marked(), format!("P{MARK}aste a tab"));
    }

    #[test]
    fn a_name_from_outside_has_no_key_and_stays_as_it_is() {
        for name in ["R&D (F).txt", "整形(K)", "&File", "a && b", "1 name"] {
            let label = MenuLabel::plain(name);
            assert_eq!(parts(&label), (name, None));
            assert_eq!(shown(&label.marked()), name);
        }
        let numbered = MenuLabel::starting_with_key(r"a C:\R&D (F).txt");
        assert_eq!(parts(&numbered), (r"a C:\R&D (F).txt", Some('A')));
        // the mark itself cannot come in with a name
        let odd = MenuLabel::plain(format!("a{MARK}b"));
        assert_eq!(parts(&odd), ("ab", None));
    }

    #[test]
    fn a_text_of_the_language_files_tells_its_key() {
        let written = |text| {
            let label = MenuLabel::written(text);
            (label.text().to_owned(), label.key())
        };
        assert_eq!(written("設定(T)..."), ("設定(T)...".into(), Some('T')));
        assert_eq!(written("指定(&NEL)"), ("指定(NEL)".into(), Some('N')));
        assert_eq!(written("指定(L&S)"), ("指定(LS)".into(), Some('S')));
        assert_eq!(written("(なし)"), ("(なし)".into(), None));
    }

    #[test]
    fn the_case_of_a_letter_does_not_count() {
        assert_eq!(fold('k'), 'K');
        assert_eq!(fold('é'), 'É');
        assert_eq!(fold('ß'), 'ß');
        assert_eq!(fold(':'), ':');
        assert_eq!(fold('あ'), 'あ');
    }

    #[test]
    fn a_menu_is_marked_for_the_program_and_plain_for_the_system() {
        gpui::actions!(menu_label_tests, [Nothing]);
        let menu = Menu::new("表示(V)").items([
            MenuItem::action("更新(R)    F5", Nothing).checked(true),
            MenuItem::separator(),
            MenuItem::submenu(Menu::new("枝(B)").items([MenuItem::action("葉", Nothing)])),
        ]);
        fn names(menu: &Menu) -> Vec<String> {
            let mut out = vec![menu.name.to_string()];
            for item in &menu.items {
                match item {
                    MenuItem::Action { name, .. } => out.push(name.to_string()),
                    MenuItem::Submenu(menu) => out.extend(names(menu)),
                    _ => {}
                }
            }
            out
        }
        let written = names(&menu);
        let marked = mark_written(menu);
        let keys: Vec<_> = names(&marked).iter().map(|name| key_in(name)).collect();
        assert_eq!(keys, [Some('V'), Some('R'), Some('B'), None]);
        assert!(matches!(
            marked.items[0],
            MenuItem::Action { checked: true, .. }
        ));
        assert_eq!(names(&for_system(marked)), written);
    }
}

//! The texts that the description of a page holds ([`super::model`], [`super::table`]).
//!
//! A page keeps the *key* of a text, and the text is asked for when it is drawn (ADR-0036): the language will change
//! while the program runs.

use matsu_i18n::Key;

/// A text of a page: a label, a title, a message.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Label {
    /// No text: a control whose caption is drawn by something else, a list without a message.
    Empty,
    /// A text of the language files.
    Key(Key),
    /// A name that is the same in every language, such as the name of an encoding.
    Name(&'static str),
    /// A text of a page that has not moved to the language files yet. It goes away, with the `From` of a `&str`
    /// and [`Choices::Raw`], when the last page has moved (the end of stage 2c of ADR-0036).
    Raw(&'static str),
}

impl Label {
    /// The text, in the language of the program. Ask for it when it is drawn and do not keep it.
    pub(crate) fn text(self) -> &'static str {
        match self {
            Label::Empty => "",
            Label::Key(key) => key.text(),
            Label::Name(text) | Label::Raw(text) => text,
        }
    }
}

impl From<Key> for Label {
    fn from(key: Key) -> Self {
        Label::Key(key)
    }
}

impl From<&'static str> for Label {
    fn from(text: &'static str) -> Self {
        Label::Raw(text)
    }
}

/// The choices of a list: the label and the number of each. A page writes them as a table of its own,
/// `const MODES: &[(Key, i32)] = &[(key!("…"), 0), …];`, and gives the table to the constructor of the control.
#[derive(Clone, Copy)]
pub(crate) enum Choices {
    Keys(&'static [(Key, i32)]),
    /// Names that are the same in every language ([`Label::Name`]).
    Names(&'static [(&'static str, i32)]),
    /// The table of a page that has not moved yet ([`Label::Raw`]).
    Raw(&'static [(&'static str, i32)]),
}

impl Choices {
    /// No choices: a control that the page draws itself, with the choices it knows.
    pub(crate) const NONE: Self = Choices::Keys(&[]);

    pub(crate) fn len(self) -> usize {
        match self {
            Choices::Keys(table) => table.len(),
            Choices::Names(table) | Choices::Raw(table) => table.len(),
        }
    }

    /// The number of the choice at `index`, which must be less than [`Self::len`].
    pub(crate) fn value(self, index: usize) -> i32 {
        match self {
            Choices::Keys(table) => table[index].1,
            Choices::Names(table) | Choices::Raw(table) => table[index].1,
        }
    }

    pub(crate) fn values(self) -> impl Iterator<Item = i32> {
        (0..self.len()).map(move |index| self.value(index))
    }

    /// The label and the number of each choice, in the order of the list.
    pub(crate) fn iter(self) -> impl Iterator<Item = (Label, i32)> {
        (0..self.len()).map(move |index| match self {
            Choices::Keys(table) => (table[index].0.into(), table[index].1),
            Choices::Names(table) => (Label::Name(table[index].0), table[index].1),
            Choices::Raw(table) => (table[index].0.into(), table[index].1),
        })
    }
}

impl From<&'static [(Key, i32)]> for Choices {
    fn from(table: &'static [(Key, i32)]) -> Self {
        Choices::Keys(table)
    }
}

impl From<&'static [(&'static str, i32)]> for Choices {
    fn from(table: &'static [(&'static str, i32)]) -> Self {
        Choices::Raw(table)
    }
}

impl<const N: usize> From<&'static [(Key, i32); N]> for Choices {
    fn from(table: &'static [(Key, i32); N]) -> Self {
        Choices::Keys(table)
    }
}

impl<const N: usize> From<&'static [(&'static str, i32); N]> for Choices {
    fn from(table: &'static [(&'static str, i32); N]) -> Self {
        Choices::Raw(table)
    }
}

#[cfg(test)]
mod tests {
    use matsu_i18n::key;

    use super::*;

    #[test]
    fn a_label_is_a_text_of_the_language_files_or_one_written_in_the_code() {
        assert_eq!(Label::from(key!("common-button-ok")).text(), "OK");
        assert_eq!(Label::from("名前(&N)").text(), "名前(&N)");
        assert_eq!(Label::Empty.text(), "");
    }

    #[test]
    fn a_table_of_choices_reads_the_same_with_keys_and_with_texts() {
        const KEYS: &[(Key, i32)] = &[
            (key!("common-button-ok"), 3),
            (key!("common-box-cancel"), 5),
        ];
        const RAW: [(&str, i32); 2] = [("OK", 3), ("キャンセル", 5)];
        for choices in [
            Choices::from(KEYS),
            Choices::Names(&RAW),
            Choices::from(&RAW),
        ] {
            let read: Vec<_> = choices.iter().map(|(l, v)| (l.text(), v)).collect();
            assert_eq!(read, RAW);
            assert_eq!(choices.values().collect::<Vec<_>>(), [3, 5]);
        }
    }
}

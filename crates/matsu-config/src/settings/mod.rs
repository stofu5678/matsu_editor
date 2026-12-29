//! Typed settings for the first editor window: the font, and the settings of a document type (tab width,
//! wrap, line numbers, what is shown, kinsoku, the encoding and line ending of new files, and the rules of the
//! coloring: comments, strings, numbers, keywords). [`DocumentTypes`] is the list of types with Sakura's 17
//! built-in ones and the choice of a type by file name.
//!
//! Everything else in the file stays in the [`Profile`](crate::Profile) as raw entries.

pub mod ai;
pub mod builtin_types;
pub mod color;
pub mod custom_menu;
pub mod display_language;
pub mod doc_types;
pub mod edit_list;
pub mod exec_history;
pub mod extra_types;
pub mod file_tree;
pub mod font;
pub mod keyword_data;
pub mod keyword_file;
pub mod keywords;
pub mod language_defaults;
pub mod macros;
pub mod main_menu;
pub mod oneliner;
pub mod print;
pub mod search_keys;
pub mod type_file;
pub mod type_list;
pub mod type_rules;
pub mod types;

pub use builtin_types::builtin_types;
pub use color::{ColorAttributes, ColorEntry, ColorSet};
pub use custom_menu::{CustomMenu, CustomMenuItem, CustomMenus};
pub use doc_types::DocumentTypes;
pub use edit_list::EditableList;
pub use exec_history::ExecHistory;
pub use extra_types::ExtraSet;
pub use font::{FontSetting, LogFont, ViewFont};
pub use keywords::{KeywordSet, KeywordSets};
pub use language_defaults::{TextDefault, convert_defaults, convert_type_name};
pub use main_menu::{MainMenu, MenuRow, RowKind};
pub use search_keys::{KeyList, SearchKeys};
pub use type_rules::{BlockComment, KeyHelpDict, LineComment, RegexKeyword};
pub use types::{NewFileKeys, TypeSettings, types_count};

//! Writes the parsed tables as Rust source.

use std::collections::HashMap;
use std::fmt::Write;

use crate::matsu_extras::{GROUPS, MENU_NAMES, NUMBERED, TEXTS};
use crate::parse::{self, Function, MenuItem, MenuKind, Tables};

/// Directory of the generated files, relative to the repository root.
pub const OUTPUT_DIR: &str = "crates/matsu-commands/src/sakura";

/// The Japanese texts of the tables, relative to the repository root.
pub const TEXTS_FILE: &str = "crates/matsu-i18n/locales/ja/commands.ftl";

/// The Japanese texts that the program writes into its settings, relative to the repository root. The names of
/// [`MENU_NAMES`] are there. Not generated.
pub const DEFAULTS_FILE: &str = "crates/matsu-i18n/locales/ja/defaults.ftl";

/// The copyright notices in the headers of the source files (`Funccode.cpp`, `CKeyBind.cpp`)
/// and the license of the Sakura repository (`LICENSE`).
const NOTICE: &str = "\
Copyright (C) 1998-2001, Norio Nakatani
Copyright (C) 2000, jepro
Copyright (C) 2001, jepro, MIK, Stonee, asa-o, Misaka, genta, hor
Copyright (C) 2002, aroka, minfu, MIK, ai, genta
Copyright (C) 2002, YAZAKI, aroka
Copyright (C) 2003, genta, MIK, Moca
Copyright (C) 2004, genta, isearch
Copyright (C) 2005, genta, MIK
Copyright (C) 2006, aroka, ryoji, fon
Copyright (C) 2007, ryoji
Copyright (C) 2008, nasukoji
Copyright (C) 2009, ryoji
Copyright (C) 2018-2022, Sakura Editor Organization

zlib License

This software is provided 'as-is', without any express or implied
warranty.  In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.";

/// Returns `(path relative to the repository root, file content)` for every generated file.
pub fn render(tables: &Tables, commit: &str) -> Result<Vec<(String, String)>, String> {
    Ok(vec![
        (
            format!("{OUTPUT_DIR}/functions.rs"),
            functions(tables, commit)?,
        ),
        (TEXTS_FILE.to_string(), texts(tables, commit)?),
        (
            format!("{OUTPUT_DIR}/key_bindings.rs"),
            key_bindings(tables, commit),
        ),
        (
            format!("{OUTPUT_DIR}/main_menu.rs"),
            main_menu(tables, commit)?,
        ),
    ])
}

/// What the row of a function says about its label.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Label {
    /// A text of its own, with its key.
    Text { key: String, text: String },
    /// One of [`NUMBERED`], by its variant of `FunctionLabel`, and the number.
    Numbered { variant: &'static str, number: u8 },
}

/// The label of `function`, if it has one. The placeholders with code 0 share the label of their code, so the key is
/// the one of the first of them.
fn label_of(tables: &Tables, function: &Function) -> Option<Label> {
    let text = matsu_label(function.label.as_ref()?);
    let numbered = NUMBERED.iter().find_map(|kind| {
        let number = function.name.strip_prefix(kind.function)?;
        (text == kind.text.replace(NUMBER, number)).then_some(Label::Numbered {
            variant: kind.variant,
            number: number.parse().ok()?,
        })
    });
    Some(numbered.unwrap_or_else(|| Label::Text {
        key: key_of(function_name(tables, function.code)),
        text,
    }))
}

/// The key of the label of a function: `command-f-fileopen` for `F_FILEOPEN`.
fn key_of(function: &str) -> String {
    format!("command-{}", function.to_lowercase().replace('_', "-"))
}

/// The keys of the function groups, in Sakura's order.
fn group_keys(tables: &Tables) -> Result<Vec<String>, String> {
    if tables.groups.len() != GROUPS.len() {
        return Err(format!(
            "{} function groups, but GROUPS has names for {}",
            tables.groups.len(),
            GROUPS.len()
        ));
    }
    Ok(GROUPS
        .iter()
        .map(|group| format!("command-group-{group}"))
        .collect())
}

/// The file of the Japanese texts, in the format of Project Fluent.
fn texts(tables: &Tables, commit: &str) -> Result<String, String> {
    let mut out =
        String::from("### The names of the functions and of their groups (ADR-0036).\n###\n");
    let sources = [parse::RC, parse::HSRC, parse::RC_H, parse::FUNCCODE_CPP];
    for line in header(commit, &sources).lines() {
        let _ = writeln!(out, "{}", line.replacen("//", "###", 1));
    }
    // The keys written so far, with the function code of a label. Only the placeholders share a code, and a key.
    let mut seen: HashMap<String, Option<u16>> = HashMap::new();
    let mut add = |out: &mut String, key: String, code: Option<u16>, text: &str| {
        match seen.get(&key) {
            Some(old) if code.is_some() && *old == code => return Ok(()),
            Some(_) => return Err(format!("two texts have the key {key}")),
            None => {}
        }
        let _ = writeln!(out, "{key} = {text}");
        seen.insert(key, code);
        Ok(())
    };
    out.push_str("## The functions, by their names in Sakura Editor\n\n");
    for function in &tables.functions {
        if let Some(Label::Text { key, text }) = label_of(tables, function) {
            add(&mut out, key, Some(function.code), &escape(&text)?)?;
        }
    }
    out.push_str("\n## The functions that differ only by a number\n\n");
    for kind in NUMBERED {
        add(&mut out, kind.key.to_string(), None, kind.text)?;
    }
    out.push_str("\n## The groups of the functions\n\n");
    for (key, group) in group_keys(tables)?.into_iter().zip(&tables.groups) {
        add(&mut out, key, None, &escape(group)?)?;
    }
    out.push_str("\n## The other texts of the lists of functions (xtask/src/matsu_extras.rs)\n\n");
    for (key, text) in TEXTS {
        add(&mut out, (*key).to_string(), None, text)?;
    }
    Ok(out)
}

/// The place of the number in a text of [`NUMBERED`].
pub const NUMBER: &str = "{ $number }";

/// `text` as it is written in a file for Fluent, where a brace is syntax. Fluent drops the blanks at the ends of a
/// text, and what starts a further line can be syntax too: a label has neither.
fn escape(text: &str) -> Result<String, String> {
    if text.is_empty() || text.contains(['\n', '\r']) || text != text.trim() {
        return Err(format!("{text:?} cannot be written as one line of a file"));
    }
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '{' => out.push_str(OPEN),
            '}' => out.push_str(CLOSE),
            _ => out.push(c),
        }
    }
    Ok(out)
}

/// A brace as a text of Fluent writes it.
const OPEN: &str = r#"{"{"}"#;
const CLOSE: &str = r#"{"}"}"#;

/// The texts of a file that [`render`] made, by their keys.
pub fn read_texts(file: &str) -> HashMap<&str, String> {
    file.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(" = "))
        .map(|(key, text)| (key, text.replace(OPEN, "{").replace(CLOSE, "}")))
        .collect()
}

/// A label as MATSU Editor shows it: Sakura's product name in it (サクラエディタ, as in
/// 「サクラエディタの全終了」) becomes ours (マツエディタ).
fn matsu_label(label: &str) -> String {
    label.replace("サクラエディタ", "マツエディタ")
}

fn header(commit: &str, sources: &[&str]) -> String {
    let mut out = String::new();
    out.push_str(
        "// @generated by `cargo xtask sakura-tables --sakura <path to a Sakura clone>`.\n",
    );
    out.push_str(
        "// Do not edit by hand; change the generator (xtask/src) and run it again.\n//\n",
    );
    let _ = writeln!(out, "// Source: Sakura Editor, commit {commit}");
    out.push_str("//   https://github.com/sakura-editor/sakura\n");
    for source in sources {
        let _ = writeln!(out, "//   {source}");
    }
    out.push_str("//\n// This file is derived from the files above and was modified: the data was converted\n");
    out.push_str(
        "// to Rust tables, names were converted to command IDs, and labels were resolved (the\n\
         // product name サクラエディタ in a label became マツエディタ). MATSU Editor's own functions\n\
         // (xtask/src/matsu_extras.rs) were added.\n//\n",
    );
    for line in NOTICE.lines() {
        if line.is_empty() {
            out.push_str("//\n");
        } else {
            let _ = writeln!(out, "// {line}");
        }
    }
    out.push('\n');
    out
}

fn functions(tables: &Tables, commit: &str) -> Result<String, String> {
    let mut out = header(
        commit,
        &[parse::HSRC, parse::RC_H, parse::RC, parse::FUNCCODE_CPP],
    );
    out.push_str("use matsu_i18n::{Key, key};\n\n");
    out.push_str("use super::{Function, FunctionKind::*, FunctionLabel::*};\n\n");
    out.push_str("/// Names of the function groups of the customize dialogs, in Sakura's order.\n");
    out.push_str("/// `Function::groups` holds indexes into this list.\n");
    out.push_str("pub static FUNCTION_GROUPS: &[Key] = &[\n");
    for key in group_keys(tables)? {
        let _ = writeln!(out, "    key!({key:?}),");
    }
    out.push_str("];\n\n");
    out.push_str("/// Every function code of `Funccode_x.hsrc` and the menu label IDs of `sakura_rc.h`, in file\n");
    out.push_str("/// order. Range markers such as `F_MENU_FIRST` are left out.\n");
    out.push_str("#[rustfmt::skip]\n");
    out.push_str("pub static FUNCTIONS: &[Function] = &[\n");
    for f in &tables.functions {
        let groups: Vec<String> = f.groups.iter().map(usize::to_string).collect();
        let groups = groups.join(", ");
        let label = match label_of(tables, f) {
            None => "None".to_string(),
            Some(Label::Text { key, .. }) => format!("Some(Text(key!({key:?})))"),
            Some(Label::Numbered { variant, number }) => format!("Some({variant}({number}))"),
        };
        let _ = writeln!(
            out,
            "    Function {{ code: {}, name: {:?}, id: {:?}, kind: {}, groups: &[{groups}], label: {label} }},",
            f.code,
            f.name,
            f.id,
            f.kind.rust_name(),
        );
    }
    out.push_str("];\n");
    Ok(out)
}

fn key_bindings(tables: &Tables, commit: &str) -> String {
    let mut out = header(commit, &[parse::KEYBIND_CPP, parse::KEYBIND_H, parse::RC]);
    out.push_str("use super::KeyBinding;\n\n");
    out.push_str(
        "/// Sakura's default key bindings (`KeyDataInit` in `CKeyBind.cpp`), in table order.\n",
    );
    out.push_str("/// `functions` holds function codes (0 = none) for: none, Shift, Ctrl, Shift+Ctrl, Alt,\n");
    out.push_str(
        "/// Shift+Alt, Ctrl+Alt, Shift+Ctrl+Alt. The comment of a row names the codes.\n",
    );
    out.push_str("#[rustfmt::skip]\n");
    out.push_str("pub static KEY_BINDINGS: &[KeyBinding] = &[\n");
    for key in &tables.keys {
        let codes: Vec<String> = key.functions.iter().map(u16::to_string).collect();
        let _ = write!(
            out,
            "    KeyBinding {{ key_code: {:#06x}, key_name: {:?}, functions: [{}] }},",
            key.key_code,
            key.key_name,
            codes.join(", "),
        );
        let names: Vec<String> = key
            .functions
            .iter()
            .enumerate()
            .filter(|&(_, &code)| code != 0)
            .map(|(slot, &code)| format!("{}={}", modifiers(slot), function_name(tables, code)))
            .collect();
        if !names.is_empty() {
            let _ = write!(out, " // {}", names.join(", "));
        }
        out.push('\n');
    }
    out.push_str("];\n");
    out
}

fn modifiers(slot: usize) -> String {
    let mut parts = Vec::new();
    if slot & 2 != 0 {
        parts.push("Ctrl");
    }
    if slot & 4 != 0 {
        parts.push("Alt");
    }
    if slot & 1 != 0 {
        parts.push("Shift");
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join("+")
    }
}

/// The Sakura name of the first function that has this code.
fn function_name(tables: &Tables, code: u16) -> &str {
    tables
        .functions
        .iter()
        .find(|f| f.code == code)
        .map_or("?", |f| f.name.as_str())
}

/// The key of the name of a menu item that belongs to no function: a node with code 0. Any other item has the label of its
/// function, which the table does not repeat.
fn own_name(tables: &Tables, item: &MenuItem) -> Result<Option<&'static str>, String> {
    let label = item.label.as_deref().map(matsu_label);
    if item.kind == MenuKind::Node && item.code == 0 {
        let key = MENU_NAMES
            .iter()
            .find(|(text, _)| Some(*text) == label.as_deref())
            .map(|(_, key)| *key);
        return match key {
            Some(key) => Ok(Some(key)),
            None => Err(format!("the node {label:?} is not in MENU_NAMES")),
        };
    }
    let function = tables.functions.iter().find(|f| f.code == item.code);
    let of_function = function.and_then(|f| f.label.as_deref()).map(matsu_label);
    if label != of_function {
        return Err(format!(
            "the menu item {} is {label:?}, but its function is {of_function:?}",
            item.code
        ));
    }
    Ok(None)
}

fn main_menu(tables: &Tables, commit: &str) -> Result<String, String> {
    let mut out = header(commit, &[parse::MAIN_MENU_INI, parse::RC, parse::HSRC]);
    out.push_str("use matsu_i18n::key;\n\nuse super::{MenuItem, MenuKind::*};\n\n");
    out.push_str("/// Whether the access keys are shown in parentheses, as in `File(F)`\n");
    out.push_str("/// (the first line of `MainMenu.ini`).\n");
    let _ = writeln!(
        out,
        "pub const KEY_PARENTHESES: bool = {};\n",
        tables.key_parentheses
    );
    out.push_str("/// Sakura's default main menu: a tree in depth-first order. `level` 0 items are the menu\n");
    out.push_str("/// bar; an item belongs to the closest earlier item with a smaller level.\n");
    out.push_str("#[rustfmt::skip]\n");
    out.push_str("pub static MAIN_MENU: &[MenuItem] = &[\n");
    for item in &tables.menu {
        let key = item
            .access_key
            .map_or("None".to_string(), |c| format!("Some({c:?})"));
        let name = own_name(tables, item)?
            .map_or("None".to_string(), |key| format!("Some(key!({key:?}))"));
        let _ = writeln!(
            out,
            "    MenuItem {{ level: {}, kind: {}, code: {}, access_key: {key}, name: {name} }},",
            item.level,
            item.kind.rust_name(),
            item.code,
        );
    }
    out.push_str("];\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::Kind;

    fn function(code: u16, name: &str, label: &str) -> Function {
        Function {
            code,
            name: name.to_string(),
            id: name.to_lowercase(),
            kind: Kind::Command,
            groups: Vec::new(),
            label: Some(label.to_string()),
        }
    }

    fn tables(functions: Vec<Function>, menu: Vec<MenuItem>) -> Tables {
        Tables {
            functions,
            groups: GROUPS.iter().map(|group| (*group).to_string()).collect(),
            keys: Vec::new(),
            key_parentheses: true,
            menu,
        }
    }

    #[test]
    fn the_texts_are_read_back_as_they_were() {
        let label = "a {b} \"c\" && = d";
        let tables = tables(vec![function(30001, "F_One_Two", label)], Vec::new());
        let file = texts(&tables, "0").unwrap();
        assert!(file.contains("command-f-one-two = a {\"{\"}b{\"}\"} \"c\" && = d\n"));
        let read = read_texts(&file);
        assert_eq!(read["command-f-one-two"], label);
        assert_eq!(read["command-group-file"], "file");
        for wrong in ["", " a", "a ", "a\nb"] {
            assert!(escape(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn two_functions_cannot_have_the_same_key() {
        let same = |code| {
            let functions = vec![function(1, "F_A_B", "x"), function(code, "F_a_b", "x")];
            texts(&tables(functions, Vec::new()), "0")
        };
        assert!(same(2).is_err());
        // the placeholders of one code share their label
        assert!(same(1).is_ok());
    }

    #[test]
    fn a_label_that_differs_only_by_its_number_is_a_numbered_one() {
        let numbered = function(31503, "F_CUSTMENU_3", "カスタムメニュー3");
        let own = function(31524, "F_CUSTMENU_24", "タブメニュー");
        let tables = tables(vec![numbered, own], Vec::new());
        let label = |at: usize| label_of(&tables, &tables.functions[at]).unwrap();
        assert_eq!(
            label(0),
            Label::Numbered {
                variant: "CustomMenu",
                number: 3
            }
        );
        assert!(matches!(label(1), Label::Text { .. }));
    }

    #[test]
    fn a_menu_item_has_the_label_of_its_function() {
        let item = |code, label: &str| MenuItem {
            level: 0,
            kind: MenuKind::Node,
            code,
            access_key: None,
            label: Some(label.to_string()),
        };
        let tables = tables(vec![function(5, "F_A", "x")], Vec::new());
        assert_eq!(own_name(&tables, &item(5, "x")), Ok(None));
        assert!(own_name(&tables, &item(5, "y")).is_err());
        assert_eq!(
            own_name(&tables, &item(0, "生成 AI")),
            Ok(Some("defaults-menu-ai"))
        );
        assert!(own_name(&tables, &item(0, "y")).is_err());
    }
}

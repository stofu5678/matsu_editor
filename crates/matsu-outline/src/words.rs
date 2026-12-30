//! The words that the analyzers and the class trees put into the names of the items.
//!
//! [`crate::tree::build_java_tree`] splits a name at `::` and `\\`, passes over what is between `<` and `>`, and takes a
//! node whose label is the name of a class and then a space for the node of that class. A word that is a part of a
//! name or of a label must not change how the tree is built, whatever the language: the signs and the space between
//! the name and the word are written by the code, and the tests below look at the words of every language.

use matsu_i18n::{Key, key};

/// `STR_OUTLINE_CPP_DEFPOS` (without its `::`) and `STR_OUTLINE_JAVA_DEFPOS`: the name that stands for the place where a
/// namespace or a class is defined.
pub(crate) const DEF_POS: Key = key!("outline-name-def-pos");
/// The length of `::` and [`DEF_POS`] in the limits that Sakura's buffers set: the one of the Japanese word, so that a
/// program has the same items in every language.
pub(crate) const DEF_POS_UNITS: usize = 6;
/// `STR_OUTLINE_CPP_NONAME`: a namespace, class, ... without a name.
pub(crate) const NO_NAME: Key = key!("outline-name-unnamed");
/// `STR_OUTLINE_PYTHON_UNDEFINED`: a definition without a name.
pub(crate) const UNDEFINED: Key = key!("outline-name-undefined");
/// `STR_OUTLINE_PYTHON_CLASS`: what a class of Python gets after its name and a space.
pub(crate) const PYTHON_CLASS: Key = key!("outline-name-python-class");
/// `STR_NO_TITLE1`: an item that the levels of a text skip.
pub(crate) const NO_TITLE: Key = key!("outline-name-no-title");

// `STR_DLGFNCLST_APND_*`: what the class trees write after a name.

/// Directly after the name, so it does not start with a space: `Foo (declaration)` would be taken for the class `Foo`. A
/// language that needs a blank there has U+00A0.
pub(crate) const DECLARE: Key = key!("outline-append-declare");
/// After the name and a space, as the next ones.
pub(crate) const CLASS: Key = key!("outline-append-class");
pub(crate) const STRUCT: Key = key!("outline-append-struct");
pub(crate) const ENUM: Key = key!("outline-append-enum");
pub(crate) const UNION: Key = key!("outline-append-union");
pub(crate) const NAMESPACE: Key = key!("outline-append-namespace");
pub(crate) const INTERFACE: Key = key!("outline-append-interface");
/// The node of the items that are in no class: a label of its own.
pub(crate) const GLOBAL: Key = key!("outline-append-global");

#[cfg(test)]
mod tests {
    use matsu_i18n::Language;

    use super::*;
    use crate::{OutlineKind, Request, TreeNode, VecSource, analyze, tree};

    #[test]
    fn no_word_of_any_language_has_a_sign_that_the_tree_reads() {
        for language in Language::ALL {
            for word in [
                DEF_POS,
                NO_NAME,
                UNDEFINED,
                PYTHON_CLASS,
                NO_TITLE,
                DECLARE,
                CLASS,
                STRUCT,
                ENUM,
                UNION,
                NAMESPACE,
                INTERFACE,
                GLOBAL,
            ] {
                let text = word.text_for(language);
                assert!(!text.is_empty(), "{language:?}: {word:?}");
                // U+00A0 is not the space that the tree looks for
                let text = match word {
                    DECLARE => text.trim_start_matches('\u{a0}'),
                    _ => text,
                };
                assert_eq!(text, text.trim(), "{language:?}: {word:?}");
                assert!(!text.contains([':', '\\', '<', '>']), "{text}");
            }
        }
    }

    /// A label that starts with a word and a space would be taken for the node of a class with the name of that word.
    #[test]
    fn a_word_that_stands_for_a_name_is_not_taken_for_a_class() {
        for language in Language::ALL {
            for word in [DEF_POS, NO_NAME, GLOBAL] {
                let text = word.text_for(language);
                let first = text.split(' ').next().unwrap();
                let could_be_a_class = first.chars().all(|c| c.is_alphanumeric() || c == '_');
                assert!(first == text || !could_be_a_class, "{language:?}: {text}");
            }
        }
    }

    /// A tree without its labels: the numbers of the nodes and of the items, nested as the nodes are.
    fn shape(nodes: &[TreeNode]) -> String {
        let shown = nodes
            .iter()
            .map(|n| format!("{}/{:?}{}", n.order, n.item, shape(&n.children)));
        format!("[{}]", shown.collect::<Vec<_>>().join(" "))
    }

    fn tree_of(kind: OutlineKind, text: &str, language: Language) -> Vec<TreeNode> {
        let request = Request {
            language,
            ..Request::new(kind)
        };
        let mut items = analyze(&VecSource::new(text), &request).items;
        tree::prepare_append_texts(&mut items, language);
        tree::build_java_tree(&items, true)
    }

    #[test]
    fn the_tree_of_a_program_has_the_same_shape_in_every_language() {
        // The names of the classes are the first words of the English texts.
        let cpp = "namespace ns {\nclass Foo {\n  void bar();\n};\nnamespace {\nclass No { void f() {} };\n\
                   class def { void f() {} };\nstruct {\n  void g() {}\n};\n}\n}\n\
                   void ns::Foo::bar() {}\nvoid def::h() {}\nvoid Global::i() {}\nint main() { return 0; }\n\
                   enum E { A };\nunion U { int a; };\n";
        let long = "x".repeat(245);
        let java = format!(
            "class Outer {{\n  void a() {{}}\n  class def {{\n    void b() {{}}\n  }}\n  void c();\n}}\n\
             class {long} {{\n}}\ninterface I {{\n  void d();\n}}\n"
        );
        for (kind, text) in [(OutlineKind::Cpp, cpp), (OutlineKind::Java, java.as_str())] {
            let japanese = shape(&tree_of(kind, text, Language::Japanese));
            for language in Language::ALL {
                assert_eq!(
                    shape(&tree_of(kind, text, language)),
                    japanese,
                    "{language:?}"
                );
            }
        }
    }

    #[test]
    fn the_names_of_the_items_are_in_the_language() {
        let names = |kind, text, language| -> Vec<String> {
            let request = Request {
                language,
                ..Request::new(kind)
            };
            let items = analyze(&VecSource::new(text), &request).items;
            items.items().iter().map(|i| i.name.clone()).collect()
        };
        let cpp = "namespace {\nclass A {\n};\n}\nclass 無名 final {\n};\n";
        assert_eq!(
            names(OutlineKind::Cpp, cpp, Language::Japanese),
            ["無名::定義位置", "無名::A", "無名"]
        );
        assert_eq!(
            names(OutlineKind::Cpp, cpp, Language::English),
            ["(unnamed)::def. pos.", "(unnamed)::A", "無名"]
        );
        let python = "class A:\n  pass\nclass :\n";
        assert_eq!(
            names(OutlineKind::Python, python, Language::Japanese),
            ["A クラス", "名称未定"]
        );
        assert_eq!(
            names(OutlineKind::Python, python, Language::English),
            ["A Class", "unset name"]
        );
        let levels = "..x\n";
        assert_eq!(
            names(OutlineKind::Wztxt, levels, Language::English),
            ["(No Title)", "2 - x"]
        );
    }
}

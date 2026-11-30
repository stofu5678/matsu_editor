//! The MIME mapping, the editing of `mimeapps.list`, and (on Unix) the whole turn on and off in
//! temporary folders in place of `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_DATA_DIRS`. The
//! tests that touch paths are the ones with a folder (`mod system_tests`) and
//! `the_packaging_files_are_what_the_code_says`; the others work on text. No test reads or writes
//! the real folders of the user, runs `xdg-mime`, or needs a program that may be missing, except
//! the one that uses the real `update-mime-database` when there is one.

use super::mime_map::{
    Mime, MimeDb, mime_of, mime_of_in, mimes_of, own_type_by_name, own_type_names, packages_xml,
};
use super::mimeapps::{Edit, Section, edit, ids};
use crate::file_association::Ext;

fn ext(token: &str) -> Ext {
    Ext::from_token(token).unwrap()
}

// --- the mapping ---

#[test]
fn the_standard_table_is_sorted_and_has_no_repeat() {
    // `mime_of` searches it by bisection.
    let table = super::mime_map::STANDARD;
    assert!(table.windows(2).all(|w| w[0].0 < w[1].0), "{table:?}");
    // Every name is a lower case MIME type of the form `type/subtype`.
    for (e, m) in table {
        assert_eq!(*e, e.to_lowercase());
        assert!(m.contains('/') && !m.contains(' '), "{m}");
    }
}

#[test]
fn an_extension_with_a_type_of_shared_mime_info_gets_it() {
    assert_eq!(mime_of(&ext("txt")), Some(Mime::Standard("text/plain")));
    assert_eq!(mime_of(&ext("C")), Some(Mime::Standard("text/x-csrc")));
    assert_eq!(mime_of(&ext("Cpp")), Some(Mime::Standard("text/x-c++src")));
    assert_eq!(mime_of(&ext("yml")), mime_of(&ext("yaml")));
    assert_eq!(mime_of(&ext("md")), Some(Mime::Standard("text/markdown")));
}

#[test]
fn extensions_that_shared_mime_info_gives_to_other_kinds_of_files_are_left_out() {
    for token in [
        "ts", "vb", "pm", "ps", "rtf", "pls", "toc", "kwd", "mts", "tsx", "sqlite3",
    ] {
        assert_eq!(mime_of(&ext(token)), None, "{token}");
    }
}

#[test]
fn an_extension_without_a_type_gets_one_of_its_own() {
    let rc = mime_of(&ext("rc")).unwrap();
    assert_eq!(rc.name(), "text/x-matsu-ext-rc");
    // A token is an extension, as on Windows: the glob is `*.rc`, never the whole name `rc`.
    let xml = packages_xml([&rc]);
    assert!(xml.contains("<glob pattern=\"*.rc\"/>"), "{xml}");
    assert!(!xml.contains("<glob pattern=\"rc\"/>"), "{xml}");
    assert!(xml.contains("<sub-class-of type=\"text/plain\"/>"), "{xml}");
    // The case does not matter (the default of shared-mime-info, and `Ext` is lower case).
    let rakefile = mime_of(&ext("Rakefile")).unwrap();
    assert_eq!(rakefile.name(), "text/x-matsu-ext-rakefile");
    let xml = packages_xml([&rakefile]);
    assert!(xml.contains("<glob pattern=\"*.rakefile\"/>"), "{xml}");
    assert!(!xml.contains("<glob pattern=\"rakefile\"/>"), "{xml}");
}

#[test]
fn a_token_that_is_not_an_extension_is_skipped() {
    // Whole file names that start with a dot are not associated (Windows never does either).
    for token in [".bashrc", ".bash_profile", ".zshrc", ".profile"] {
        assert_eq!(mime_of(&ext(token)), None, "{token}");
    }
    // Tokens that cannot form the glob `*.<token>`.
    for token in ["..x", ".", "a.", "a..b", "a b", "日本語"] {
        if let Some(e) = Ext::from_token(token) {
            assert_eq!(mime_of(&e), None, "{token}");
        }
    }
    // No type of MATSU's own is ever a whole name.
    assert_eq!(own_type_by_name("text/x-matsu-file-bashrc"), None);
    assert_eq!(own_type_by_name("text/x-matsu-ext-.bashrc"), None);
}

#[test]
fn the_package_names_standard_types_only() {
    let (line, xml) = expected_packaging();
    assert!(!line.contains("x-matsu"), "{line}");
    assert!(
        line.contains("text/plain;") && line.contains("text/x-csrc;"),
        "{line}"
    );
    // The types of MATSU's own are in the XML of the tar.gz (for the user) and nowhere else.
    assert!(xml.contains("text/x-matsu-ext-rc"), "{xml}");
}

fn db(lines: &str) -> MimeDb {
    MimeDb::from_globs2([lines])
}

#[test]
fn a_users_extension_that_the_database_has_a_text_type_for_gets_that_type() {
    let db = db("50:application/xml:*.xml\n50:text/csv:*.csv\n50:text/x-log:*.logx\n");
    assert_eq!(
        mime_of_in(&ext("xml"), Some(&db)),
        Some(Mime::Known("application/xml".to_owned()))
    );
    assert_eq!(
        mime_of_in(&ext("csv"), Some(&db)).unwrap().name(),
        "text/csv"
    );
    // Without the database the tables decide: a type of MATSU's own.
    assert!(matches!(mime_of(&ext("csv")), Some(Mime::Own(_))));
    // The case of the pattern does not matter.
    let upper = MimeDb::from_globs2(["50:text/csv:*.CSV\n"]);
    assert_eq!(
        mime_of_in(&ext("csv"), Some(&upper)).unwrap().name(),
        "text/csv"
    );
}

#[test]
fn a_users_extension_with_a_type_that_is_not_text_or_with_two_types_is_left_out() {
    let db = db(
        "50:image/png:*.png\n50:video/mp2t:*.m2ts\n50:text/x-a:*.amb\n50:text/x-b:*.amb\n\
         50:application/octet-stream:*.bin\n",
    );
    for token in ["png", "m2ts", "amb", "bin"] {
        assert_eq!(mime_of_in(&ext(token), Some(&db)), None, "{token}");
    }
}

#[test]
fn only_an_extension_that_nobody_has_gets_a_type_of_matsus_own() {
    // Types of MATSU's own that the user's database already holds do not count as "taken".
    let db = db("50:text/x-matsu-ext-foo:*.foo\n50:application/xml:*.xml\n");
    let foo = mime_of_in(&ext("foo"), Some(&db)).unwrap();
    assert_eq!(foo.name(), "text/x-matsu-ext-foo");
    assert!(matches!(foo, Mime::Own(_)));
    // The whole name `Makefile` of the database is not looked up: the token is the extension
    // `.makefile`, which no pattern names.
    let named = MimeDb::from_globs2(["50:text/x-makefile:Makefile\n"]);
    let makefile = mime_of_in(&ext("Makefile"), Some(&named)).unwrap();
    assert_eq!(makefile.name(), "text/x-matsu-ext-makefile");
    assert!(matches!(
        mime_of_in(&ext("Gemfile"), Some(&named)),
        Some(Mime::Own(_))
    ));
    // The table still wins for the default list.
    assert_eq!(
        mime_of_in(&ext("txt"), Some(&db)),
        Some(Mime::Standard("text/plain"))
    );
    assert_eq!(mime_of_in(&ext("ts"), Some(&db)), None);
}

#[test]
fn the_extension_is_matched_as_a_probe_name_against_every_pattern_of_the_database() {
    let db = db(
        "50:image/png:*.png\n50:text/x-readme:readme*\n50:text/x-set:*.[qr]\n\
                 50:text/x-k:*.k\n50:text/x-bigk:*.K:cs\n50:text/x-csrc:*.c\n50:text/x-c++src:*.C:cs\n",
    );
    // `README` is the extension `.readme`: `readme*` names no file `x.readme`, so it is free, and
    // only `*.readme` is written, never the whole name.
    let readme = mime_of_in(&ext("README"), Some(&db)).unwrap();
    assert!(matches!(readme, Mime::Own(_)), "{readme:?}");
    let xml = packages_xml([&readme]);
    assert!(xml.contains("<glob pattern=\"*.readme\"/>"), "{xml}");
    assert!(!xml.contains("<glob pattern=\"readme\"/>"), "{xml}");
    // A set pattern counts: `*.[qr]` is the type of `.q` and `.r`.
    assert_eq!(
        mime_of_in(&ext("q"), Some(&db)).unwrap().name(),
        "text/x-set"
    );
    assert_eq!(
        mime_of_in(&ext("r"), Some(&db)).unwrap().name(),
        "text/x-set"
    );
    assert!(matches!(
        mime_of_in(&ext("s"), Some(&db)),
        Some(Mime::Own(_))
    ));
    // The flag `cs` is honoured: `*.K` does not name `.k`, so `k` is not made ambiguous.
    assert_eq!(mime_of_in(&ext("k"), Some(&db)).unwrap().name(), "text/x-k");
    // `c` stays the C type, not made ambiguous by the capital `*.C`.
    assert_eq!(
        mime_of_in(&ext("c"), Some(&db)),
        Some(Mime::Standard("text/x-csrc"))
    );
    // A non-text type of the pattern leaves the extension out.
    assert_eq!(mime_of_in(&ext("png"), Some(&db)), None);
    // An extension of several parts is free when no pattern names a file `x.foo.bar`; `*.png`
    // names `x.photo.png`, so `photo.png` is not.
    let multi = mime_of_in(&ext("foo.bar"), Some(&db)).unwrap();
    assert!(matches!(multi, Mime::Own(_)), "{multi:?}");
    assert_eq!(mime_of_in(&ext("photo.png"), Some(&db)), None);
    // Without a database, the multi-part extension is `*.tar.gz`, and with `*.gz` it is left out.
    let tar = mime_of(&ext("tar.gz")).unwrap();
    assert!(packages_xml([&tar]).contains("<glob pattern=\"*.tar.gz\"/>"));
    let gz = MimeDb::from_globs2(["50:application/gzip:*.gz\n"]);
    assert_eq!(mime_of_in(&ext("tar.gz"), Some(&gz)), None);
}

#[test]
fn the_glob_of_shared_mime_info_is_matched_as_a_whole() {
    use super::mime_map::glob_match;
    assert!(glob_match("*.png", "photo.png"));
    assert!(!glob_match("*.png", "photo.png.bak"));
    assert!(glob_match("a?c", "abc") && !glob_match("a?c", "ac"));
    assert!(glob_match("file[0-9].dat", "file4.dat") && !glob_match("file[0-9].dat", "filex.dat"));
    assert!(glob_match("[!a]bc", "xbc") && !glob_match("[!a]bc", "abc"));
    assert!(glob_match("*", "") && glob_match("a*b*c", "aXXbYYc"));
    assert!(
        glob_match("[x", "[x"),
        "a bracket that is not closed is a plain character"
    );
}

#[test]
fn a_token_with_a_dot_inside_is_an_extension_of_several_parts() {
    // `.tar.gz`, as Windows writes it: the glob is `*.foo.bar`, never the whole name `foo.bar`.
    let mime = mime_of(&ext("foo.bar")).unwrap();
    assert_eq!(mime.name(), "text/x-matsu-ext-foo.bar");
    let xml = packages_xml([&mime]);
    assert!(xml.contains("<glob pattern=\"*.foo.bar\"/>"), "{xml}");
    assert!(!xml.contains("<glob pattern=\"foo.bar\"/>"), "{xml}");
    assert_eq!(own_type_by_name(&mime.name()), Some(mime));
}

#[test]
fn a_name_that_cannot_be_part_of_a_type_gets_none() {
    for token in ["日本語", "a b", "x<y", "a\"b", &"x".repeat(41)] {
        if let Some(e) = Ext::from_token(token) {
            assert_eq!(mime_of(&e), None, "{token}");
        }
    }
}

#[test]
fn the_xml_is_sorted_and_has_each_type_once() {
    let a = mime_of(&ext("zzz")).unwrap();
    let b = mime_of(&ext("aaa")).unwrap();
    let std = mime_of(&ext("txt")).unwrap();
    let xml = packages_xml([&a, &b, &a, &std]);
    assert_eq!(
        own_type_names(&xml),
        ["text/x-matsu-ext-aaa", "text/x-matsu-ext-zzz"]
    );
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mime-info "));
    assert!(xml.ends_with("</mime-info>\n"));
    assert!(!xml.contains("text/plain\">"), "no XML for a standard type");
}

#[test]
fn an_own_type_is_found_again_by_its_name() {
    for token in ["rc", "rakefile", "c++x", "tar.gz"] {
        let mime = mime_of(&ext(token)).unwrap();
        assert_eq!(own_type_by_name(&mime.name()), Some(mime), "{token}");
    }
    assert_eq!(own_type_by_name("text/plain"), None);
    assert_eq!(own_type_by_name("text/x-matsu-ext-"), None);
    assert_eq!(own_type_by_name("text/x-matsu-ext-ts"), None);
    assert_eq!(own_type_by_name("text/x-matsu-ext-A"), None);
}

#[test]
fn a_type_of_the_list_maps_each_extension_once() {
    let mimes = mimes_of("c,cpp,ts,h,C,日本語");
    let names: Vec<String> = mimes.iter().map(|(_, m)| m.name().into_owned()).collect();
    assert_eq!(names, ["text/x-csrc", "text/x-c++src", "text/x-chdr"]);
    assert!(mimes_of("ts,rtf").is_empty());
    assert!(mimes_of("").is_empty());
}

/// The file of the packages, with the line endings of Git on Windows taken out.
fn packaging_file(name: &str) -> (std::path::PathBuf, String) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packaging/linux")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    (path, text)
}

/// The `MimeType=` line of the packages (the standard types of the default type list, and no type of
/// MATSU's own: the package must not change what opens a file) and the XML of the tar.gz (the types
/// of MATSU's own, for `install-user.sh --with-mime`, user level only). Run the test with
/// `MATSU_WRITE_PACKAGING=1` to write the two files from the code (the `.desktop` file is changed
/// only in that line).
fn expected_packaging() -> (String, String) {
    let types = matsu_config::settings::DocumentTypes::builtin();
    let mut names = std::collections::BTreeSet::new();
    let mut mimes = Vec::new();
    for t in types.iter() {
        for (_, mime) in mimes_of(&t.type_exts) {
            if matches!(mime, Mime::Standard(_)) {
                names.insert(mime.name().into_owned());
            }
            mimes.push(mime);
        }
    }
    let mut line = String::from("MimeType=");
    for name in &names {
        line.push_str(name);
        line.push(';');
    }
    (line, packages_xml(&mimes))
}

#[test]
fn the_packaging_files_are_what_the_code_says() {
    let (line, xml) = expected_packaging();
    let (desktop_path, desktop) = packaging_file("io.github.stofu5678.matsu-editor.desktop");
    let (xml_path, current_xml) = packaging_file("io.github.stofu5678.matsu-editor.xml");
    if std::env::var_os("MATSU_WRITE_PACKAGING").is_some() {
        let new_desktop: Vec<String> = desktop
            .lines()
            .map(|l| {
                if l.starts_with("MimeType=") {
                    line.clone()
                } else {
                    l.to_owned()
                }
            })
            .collect();
        std::fs::write(&desktop_path, new_desktop.join("\n") + "\n").unwrap();
        std::fs::write(&xml_path, &xml).unwrap();
        return;
    }
    let found: Vec<&str> = desktop
        .lines()
        .filter(|l| l.starts_with("MimeType="))
        .collect();
    assert_eq!(found, [line.as_str()], "run with MATSU_WRITE_PACKAGING=1");
    assert_eq!(current_xml, xml, "run with MATSU_WRITE_PACKAGING=1");
}

#[test]
fn the_default_list_has_no_name_that_is_declared_twice_or_clashes() {
    // A standard type is never also an own one; own names do not repeat for different tokens.
    let types = matsu_config::settings::DocumentTypes::builtin();
    let mut own = std::collections::BTreeMap::new();
    for t in types.iter() {
        for (e, mime) in mimes_of(&t.type_exts) {
            if let Mime::Own(_) = mime {
                let was = own.insert(mime.name().into_owned(), e.as_str().to_owned());
                assert!(was.is_none_or(|w| w == e.as_str()), "{}", mime.name());
            }
        }
    }
    assert!(own.len() > 10, "{own:?}");
}

// --- mimeapps.list ---

const ID: &str = "matsu.desktop";

fn on(text: &str, section: Section, mime: &str) -> String {
    edit(text, section, mime, ID, Edit::Add)
}

fn off(text: &str, section: Section, mime: &str) -> String {
    edit(text, section, mime, ID, Edit::Remove)
}

#[test]
fn an_empty_file_gets_the_section_and_the_line() {
    assert_eq!(
        on("", Section::Default, "text/plain"),
        "[Default Applications]\ntext/plain=matsu.desktop;\n"
    );
    assert_eq!(off("", Section::Default, "text/plain"), "");
}

#[test]
fn a_new_section_goes_to_the_end_after_a_blank_line() {
    let text = "[Added Associations]\ntext/plain=a.desktop;\n";
    assert_eq!(
        on(text, Section::Default, "text/x-csrc"),
        "[Added Associations]\ntext/plain=a.desktop;\n\n[Default Applications]\ntext/x-csrc=matsu.desktop;\n"
    );
    // A file without a line ending at the end, and one that ends with a blank line.
    assert_eq!(
        on(
            "[Added Associations]\nx/y=a;",
            Section::Default,
            "text/plain"
        ),
        "[Added Associations]\nx/y=a;\n\n[Default Applications]\ntext/plain=matsu.desktop;\n"
    );
    assert_eq!(
        on(
            "[Added Associations]\nx/y=a;\n\n",
            Section::Default,
            "text/plain"
        ),
        "[Added Associations]\nx/y=a;\n\n[Default Applications]\ntext/plain=matsu.desktop;\n"
    );
}

#[test]
fn a_line_is_added_at_the_end_of_its_section_before_the_next_one() {
    let text = "# my settings\n[Default Applications]\ntext/html=firefox.desktop;\n\n[Added Associations]\ntext/plain=a.desktop;\n";
    assert_eq!(
        on(text, Section::Default, "text/plain"),
        "# my settings\n[Default Applications]\ntext/html=firefox.desktop;\ntext/plain=matsu.desktop;\n\n[Added Associations]\ntext/plain=a.desktop;\n"
    );
}

#[test]
fn the_default_goes_first_and_the_other_applications_stay_behind_it() {
    let text = "[Default Applications]\ntext/plain=gedit.desktop;kate.desktop;\n";
    let after = on(text, Section::Default, "text/plain");
    assert_eq!(
        after,
        "[Default Applications]\ntext/plain=matsu.desktop;gedit.desktop;kate.desktop;\n"
    );
    assert_eq!(ids(&after, Section::Default, "text/plain")[0], ID);
    // Turning it on again changes nothing; turning it off gives the old line back.
    assert_eq!(on(&after, Section::Default, "text/plain"), after);
    assert_eq!(off(&after, Section::Default, "text/plain"), text);
}

#[test]
fn an_entry_that_is_further_back_moves_to_the_front() {
    let text = "[Default Applications]\ntext/plain=gedit.desktop;matsu.desktop;\n";
    assert_eq!(
        on(text, Section::Default, "text/plain"),
        "[Default Applications]\ntext/plain=matsu.desktop;gedit.desktop;\n"
    );
}

#[test]
fn other_applications_and_other_types_are_never_touched() {
    let text = "[Default Applications]\ntext/plain=gedit.desktop;\ntext/html=firefox.desktop;\n";
    // Turning it off for a type that names only another application: nothing changes.
    assert_eq!(off(text, Section::Default, "text/plain"), text);
    assert_eq!(off(text, Section::Default, "text/x-csrc"), text);
    assert_eq!(off(text, Section::Added, "text/plain"), text);
    // Turning it off removes the line that has only MATSU, and only that.
    let with = on(text, Section::Default, "text/x-csrc");
    assert_eq!(off(&with, Section::Default, "text/x-csrc"), text);
}

#[test]
fn a_line_that_has_only_matsu_goes_away_and_a_longer_one_keeps_the_rest() {
    let text = "[Added Associations]\ntext/plain=matsu.desktop;a.desktop;\ntext/html=matsu.desktop;\nx/y=z.desktop;\n";
    assert_eq!(
        off(
            &off(text, Section::Added, "text/plain"),
            Section::Added,
            "text/html"
        ),
        "[Added Associations]\ntext/plain=a.desktop;\nx/y=z.desktop;\n"
    );
}

#[test]
fn added_associations_get_the_entry_last_and_once() {
    let text = "[Added Associations]\ntext/plain=a.desktop;\n";
    let after = on(text, Section::Added, "text/plain");
    assert_eq!(
        after,
        "[Added Associations]\ntext/plain=a.desktop;matsu.desktop;\n"
    );
    assert_eq!(on(&after, Section::Added, "text/plain"), after);
}

#[test]
fn the_same_type_in_another_section_is_another_line() {
    let text = "[Added Associations]\ntext/plain=a.desktop;\n[Default Applications]\ntext/plain=b.desktop;\n";
    assert_eq!(ids(text, Section::Added, "text/plain"), ["a.desktop"]);
    assert_eq!(ids(text, Section::Default, "text/plain"), ["b.desktop"]);
    assert!(ids(text, Section::Removed, "text/plain").is_empty());
    assert_eq!(
        on(text, Section::Default, "text/plain"),
        "[Added Associations]\ntext/plain=a.desktop;\n[Default Applications]\ntext/plain=matsu.desktop;b.desktop;\n"
    );
}

#[test]
fn comments_blank_lines_and_odd_lines_stay() {
    let text = "# top\n\n[Default Applications]\n# the editor\ntext/plain=gedit.desktop;\n\n   \n[Unknown Section]\nfoo=bar\n";
    let after = on(text, Section::Default, "text/plain");
    assert_eq!(
        after,
        "# top\n\n[Default Applications]\n# the editor\ntext/plain=matsu.desktop;gedit.desktop;\n\n   \n[Unknown Section]\nfoo=bar\n"
    );
    assert_eq!(off(&after, Section::Default, "text/plain"), text);
    // A comment that looks like a line is not a line.
    let commented = "[Default Applications]\n#text/plain=gedit.desktop;\n";
    assert_eq!(
        on(commented, Section::Default, "text/plain"),
        "[Default Applications]\n#text/plain=gedit.desktop;\ntext/plain=matsu.desktop;\n"
    );
}

#[test]
fn a_file_with_crlf_keeps_it_and_new_lines_use_it() {
    let text = "[Default Applications]\r\ntext/plain=gedit.desktop;\r\n";
    let after = on(text, Section::Default, "text/plain");
    assert_eq!(
        after,
        "[Default Applications]\r\ntext/plain=matsu.desktop;gedit.desktop;\r\n"
    );
    let added = on(&after, Section::Default, "text/html");
    assert_eq!(
        added,
        "[Default Applications]\r\ntext/plain=matsu.desktop;gedit.desktop;\r\ntext/html=matsu.desktop;\r\n"
    );
    assert!(!added.replace("\r\n", "").contains('\n'));
    // A new section too, and the way back.
    let sectioned = on(&added, Section::Added, "text/html");
    assert!(sectioned.ends_with("\r\n\r\n[Added Associations]\r\ntext/html=matsu.desktop;\r\n"));
    assert!(!sectioned.replace("\r\n", "").contains('\n'));
    assert_eq!(off(&added, Section::Default, "text/html"), after);
    assert_eq!(off(&after, Section::Default, "text/plain"), text);
}

#[test]
fn the_last_line_without_a_line_ending_is_handled() {
    let text = "[Default Applications]\ntext/plain=gedit.desktop;";
    assert_eq!(
        on(text, Section::Default, "text/plain"),
        "[Default Applications]\ntext/plain=matsu.desktop;gedit.desktop;"
    );
    assert_eq!(
        on(text, Section::Default, "text/html"),
        "[Default Applications]\ntext/plain=gedit.desktop;\ntext/html=matsu.desktop;\n"
    );
    assert_eq!(
        off(
            "[Default Applications]\ntext/plain=matsu.desktop;",
            Section::Default,
            "text/plain"
        ),
        ""
    );
}

#[test]
fn spaces_around_the_key_and_the_value_are_read_and_the_key_is_kept() {
    let text = "[Default Applications]\ntext/plain = a.desktop; matsu.desktop ;\n";
    assert_eq!(
        ids(text, Section::Default, "text/plain"),
        ["a.desktop", "matsu.desktop"]
    );
    assert_eq!(
        off(text, Section::Default, "text/plain"),
        "[Default Applications]\ntext/plain =a.desktop;\n"
    );
}

#[test]
fn matsu_is_taken_out_of_the_removed_associations_only() {
    let text = "[Removed Associations]\ntext/plain=matsu.desktop;other.desktop;\n";
    assert_eq!(
        off(text, Section::Removed, "text/plain"),
        "[Removed Associations]\ntext/plain=other.desktop;\n"
    );
}

#[test]
fn a_file_that_an_edit_does_not_change_comes_back_byte_for_byte() {
    let text = "weird\r\n[Default Applications]\r\n\n text/plain=a ;\n# x\r\n";
    assert_eq!(off(text, Section::Default, "text/plain"), text);
    assert_eq!(off(text, Section::Added, "text/plain"), text);
}

// --- the whole turn on and off, in folders of a test (Unix paths) ---

#[cfg(unix)]
mod system_tests {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::ffi::OsString;
    use std::fs;
    use std::io;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use super::super::mimeapps::{Section, ids};
    use super::super::system::{
        DESKTOP_ID, Dirs, Real, Tools, USER_XML, apply, apply_with, query_default_with,
        run_with_deadline, state,
    };
    use crate::file_association::Change;

    /// The folders of one test: `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and one folder of
    /// `XDG_DATA_DIRS`, all inside a temporary folder.
    struct Env {
        _root: tempfile::TempDir,
        dirs: Dirs,
        root: PathBuf,
    }

    impl Env {
        fn new() -> Self {
            let root_dir = tempfile::tempdir().unwrap();
            let root = root_dir.path().to_path_buf();
            let vars: HashMap<&str, OsString> = HashMap::from([
                ("HOME", root.join("home").into_os_string()),
                ("XDG_CONFIG_HOME", root.join("config").into_os_string()),
                ("XDG_DATA_HOME", root.join("data").into_os_string()),
                ("XDG_DATA_DIRS", root.join("share").into_os_string()),
            ]);
            let dirs = Dirs::from_lookup(|name| vars.get(name).cloned()).unwrap();
            Self {
                _root: root_dir,
                dirs,
                root,
            }
        }

        /// Installs a `.desktop` file that names `mimes` in the system folder.
        fn install(&self, mimes: &str) {
            let dir = self.root.join("share/applications");
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join(DESKTOP_ID),
                format!("[Desktop Entry]\nType=Application\nName=MATSU Editor\nMimeType={mimes}\nKeywords=a;\n"),
            )
            .unwrap();
        }

        /// The database of the system has these lines of `globs2`.
        fn install_types_with_globs(&self, lines: &[&str]) {
            let dir = self.root.join("share/mime");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("globs2"), lines.concat()).unwrap();
        }

        /// The database of the system knows these types (the package's XML was processed).
        fn install_types(&self, names: &[&str]) {
            let dir = self.root.join("share/mime");
            fs::create_dir_all(&dir).unwrap();
            let lines: String = names.iter().map(|n| format!("50:{n}:*.x\n")).collect();
            fs::write(dir.join("globs2"), lines).unwrap();
        }

        fn mimeapps(&self) -> PathBuf {
            self.dirs.config_home.join("mimeapps.list")
        }

        fn write_mimeapps(&self, text: &str) {
            fs::create_dir_all(&self.dirs.config_home).unwrap();
            fs::write(self.mimeapps(), text).unwrap();
        }

        fn read_mimeapps(&self) -> String {
            fs::read_to_string(self.mimeapps()).unwrap_or_default()
        }

        fn user_xml(&self) -> PathBuf {
            self.dirs.data_home.join("mime/packages").join(USER_XML)
        }
    }

    /// `update-mime-database` in place: writes `globs2` of the types in the XML of the folder, or
    /// does nothing when it is `missing`.
    struct Fake {
        missing: bool,
        calls: Cell<u32>,
        dirs: RefCell<Vec<PathBuf>>,
    }

    impl Fake {
        fn new(missing: bool) -> Self {
            Self {
                missing,
                calls: Cell::new(0),
                dirs: RefCell::new(Vec::new()),
            }
        }
    }

    impl Tools for Fake {
        fn update_mime_database(&self, dir: &Path) -> io::Result<bool> {
            if self.missing {
                return Ok(false);
            }
            self.calls.set(self.calls.get() + 1);
            self.dirs.borrow_mut().push(dir.to_path_buf());
            let mut globs2 = String::from("# Generated by the test\n");
            if let Ok(entries) = fs::read_dir(dir.join("packages")) {
                for entry in entries {
                    let xml = fs::read_to_string(entry?.path())?;
                    let mut current = String::new();
                    for line in xml.lines().map(str::trim) {
                        if let Some(rest) = line.strip_prefix("<mime-type type=\"") {
                            current = rest.split('"').next().unwrap().to_owned();
                        } else if let Some(rest) = line.strip_prefix("<glob pattern=\"") {
                            globs2.push_str(&format!(
                                "50:{current}:{}\n",
                                rest.split('"').next().unwrap()
                            ));
                        }
                    }
                }
            }
            fs::write(dir.join("globs2"), globs2)?;
            Ok(true)
        }
    }

    const PLAIN: &str = "text/plain;text/x-log;text/x-csrc;";

    #[test]
    fn the_folders_follow_the_specification() {
        let get = |vars: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                vars.iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| OsString::from(v))
            }
        };
        let defaults = Dirs::from_lookup(get(&[("HOME", "/home/u")])).unwrap();
        assert_eq!(defaults.config_home, Path::new("/home/u/.config"));
        assert_eq!(defaults.data_home, Path::new("/home/u/.local/share"));
        assert_eq!(
            defaults.data_dirs,
            [Path::new("/usr/local/share"), Path::new("/usr/share")]
        );
        // A relative or empty value counts as not set; the list keeps its absolute entries.
        let odd = Dirs::from_lookup(get(&[
            ("HOME", "/home/u"),
            ("XDG_CONFIG_HOME", "relative/dir"),
            ("XDG_DATA_HOME", ""),
            ("XDG_DATA_DIRS", "rel:/opt/share:/srv/share"),
        ]))
        .unwrap();
        assert_eq!(odd.config_home, Path::new("/home/u/.config"));
        assert_eq!(odd.data_home, Path::new("/home/u/.local/share"));
        assert_eq!(
            odd.data_dirs,
            [Path::new("/opt/share"), Path::new("/srv/share")]
        );
        // Without HOME and the XDG variables there is no folder.
        assert!(Dirs::from_lookup(get(&[])).is_err());
        let set =
            Dirs::from_lookup(get(&[("XDG_CONFIG_HOME", "/c"), ("XDG_DATA_HOME", "/d")])).unwrap();
        assert_eq!(set.config_home, Path::new("/c"));
    }

    #[test]
    fn turning_on_a_standard_type_and_off_again_gives_the_file_back() {
        let env = Env::new();
        env.install(PLAIN);
        let original = "# mine\n[Default Applications]\ntext/plain=gedit.desktop;\ntext/html=firefox.desktop;\n\n[Added Associations]\ntext/plain=gedit.desktop;\n";
        env.write_mimeapps(original);
        let tools = Fake::new(false);

        let before = state(&env.dirs, "txt,log").unwrap();
        assert!(
            before.available && before.menu && !before.default,
            "{before:?}"
        );

        apply(&env.dirs, &tools, "txt,log", Change::Default(true)).unwrap();
        let on = env.read_mimeapps();
        assert_eq!(
            on,
            "# mine\n[Default Applications]\ntext/plain=matsu.desktop;gedit.desktop;\ntext/html=firefox.desktop;\ntext/x-log=matsu.desktop;\n\n[Added Associations]\ntext/plain=gedit.desktop;\n"
                .replace("matsu.desktop", DESKTOP_ID)
        );
        let now = state(&env.dirs, "txt,log").unwrap();
        assert!(now.menu && now.default, "{now:?}");
        // A type that was not turned on is not shown as on.
        assert!(!state(&env.dirs, "txt,c").unwrap().default);
        // Nothing was needed from the XML tools: the `.desktop` file names these types.
        assert_eq!(tools.calls.get(), 0);
        assert!(!env.user_xml().exists());

        apply(&env.dirs, &tools, "txt,log", Change::Default(false)).unwrap();
        assert_eq!(env.read_mimeapps(), original);
        assert!(!state(&env.dirs, "txt,log").unwrap().default);
    }

    #[test]
    fn a_type_that_the_desktop_file_does_not_name_is_added_to_the_associations() {
        let env = Env::new();
        env.install("text/plain;");
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "py", Change::Default(true)).unwrap();
        let text = env.read_mimeapps();
        assert_eq!(ids(&text, Section::Added, "text/x-python"), [DESKTOP_ID]);
        assert_eq!(ids(&text, Section::Default, "text/x-python"), [DESKTOP_ID]);
        assert!(state(&env.dirs, "py").unwrap().menu);
        apply(&env.dirs, &tools, "py", Change::Default(false)).unwrap();
        // Everything MATSU wrote is gone; the file has no line of any application left.
        let text = env.read_mimeapps();
        assert!(!text.contains("text/x-python"), "{text}");
    }

    #[test]
    fn a_removed_association_of_matsu_is_taken_out_when_it_is_turned_on() {
        let env = Env::new();
        env.install(PLAIN);
        env.write_mimeapps(&format!(
            "[Removed Associations]\ntext/plain={DESKTOP_ID};other.desktop;\n"
        ));
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        let text = env.read_mimeapps();
        assert_eq!(
            ids(&text, Section::Removed, "text/plain"),
            ["other.desktop"]
        );
    }

    #[test]
    fn an_extension_without_a_type_is_declared_in_the_user_xml_and_forgotten_again() {
        let env = Env::new();
        env.install("text/plain;");
        let tools = Fake::new(false);
        let original = "[Default Applications]\ntext/html=firefox.desktop;\n";
        env.write_mimeapps(original);

        apply(&env.dirs, &tools, "rc,hm,tar.gz", Change::Default(true)).unwrap();
        let xml = fs::read_to_string(env.user_xml()).unwrap();
        for name in [
            "text/x-matsu-ext-rc",
            "text/x-matsu-ext-hm",
            "text/x-matsu-ext-tar.gz",
        ] {
            assert!(
                xml.contains(&format!("<mime-type type=\"{name}\">")),
                "{xml}"
            );
        }
        assert_eq!(tools.calls.get(), 1);
        assert_eq!(*tools.dirs.borrow(), [env.dirs.data_home.join("mime")]);
        let s = state(&env.dirs, "rc,hm,tar.gz").unwrap();
        assert!(s.menu && s.default && s.inactive.is_empty(), "{s:?}");
        let text = env.read_mimeapps();
        assert_eq!(
            ids(&text, Section::Default, "text/x-matsu-ext-rc"),
            [DESKTOP_ID]
        );
        assert_eq!(
            ids(&text, Section::Added, "text/x-matsu-ext-rc"),
            [DESKTOP_ID]
        );
        assert_eq!(
            ids(&text, Section::Default, "text/html"),
            ["firefox.desktop"]
        );

        // Turning on again changes nothing and does not run the tool again.
        apply(&env.dirs, &tools, "rc,hm,tar.gz", Change::Default(true)).unwrap();
        assert_eq!(tools.calls.get(), 1);
        assert_eq!(env.read_mimeapps(), text);

        // Turning one off keeps the types of the others.
        apply(&env.dirs, &tools, "rc", Change::Default(false)).unwrap();
        let xml = fs::read_to_string(env.user_xml()).unwrap();
        assert!(!xml.contains("matsu-ext-rc\""), "{xml}");
        assert!(xml.contains("matsu-ext-hm"), "{xml}");
        assert!(!state(&env.dirs, "rc").unwrap().default);
        assert!(state(&env.dirs, "hm").unwrap().default);

        apply(&env.dirs, &tools, "hm,tar.gz", Change::Default(false)).unwrap();
        // The file stays, with no type in it, and the database was told.
        assert!(
            !fs::read_to_string(env.user_xml())
                .unwrap()
                .contains("<mime-type")
        );
        assert_eq!(env.read_mimeapps(), original);
        assert_eq!(tools.calls.get(), 3);
    }

    #[test]
    fn without_update_mime_database_the_type_is_written_but_not_active() {
        let env = Env::new();
        env.install("text/plain;");
        apply(&env.dirs, &Fake::new(true), "rc", Change::Default(true)).unwrap();
        assert!(env.user_xml().exists());
        let s = state(&env.dirs, "rc").unwrap();
        assert_eq!(s.inactive, ["rc"]);
        // Not on: the default is written, but the type is not active.
        assert!(!s.menu && !s.default, "{s:?}");
        // Once the program is there, the next turn on activates it, with the file unchanged.
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "rc", Change::Default(true)).unwrap();
        assert_eq!(tools.calls.get(), 1);
        let s = state(&env.dirs, "rc").unwrap();
        assert!(s.menu && s.default && s.inactive.is_empty(), "{s:?}");
    }

    #[test]
    fn a_click_on_an_inactive_type_retries_the_activation_and_does_not_turn_it_off() {
        let env = Env::new();
        env.install("text/plain;");
        apply(&env.dirs, &Fake::new(true), "rc", Change::Default(true)).unwrap();
        let xml_before = fs::read_to_string(env.user_xml()).unwrap();
        // The box shows "off" (default is false), so the click asks for "on": the same call as the
        // first one, with the program installed now.
        let shown = state(&env.dirs, "rc").unwrap();
        assert!(!shown.default);
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "rc", Change::Default(!shown.default)).unwrap();
        assert_eq!(tools.calls.get(), 1);
        assert_eq!(fs::read_to_string(env.user_xml()).unwrap(), xml_before);
        let s = state(&env.dirs, "rc").unwrap();
        assert!(s.menu && s.default && s.inactive.is_empty(), "{s:?}");
    }

    #[test]
    fn a_users_extension_with_a_type_in_the_database_uses_it() {
        let env = Env::new();
        env.install("text/plain;");
        env.install_types_with_globs(&["50:text/csv:*.csv\n", "50:application/xml:*.xml\n"]);
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "csv,xml,qqq", Change::Default(true)).unwrap();
        let text = env.read_mimeapps();
        // The types of the database get the default (and the association, the `.desktop` file does
        // not name them); the unclaimed one gets a type of MATSU's own in the user's XML.
        assert_eq!(ids(&text, Section::Default, "text/csv"), [DESKTOP_ID]);
        assert_eq!(
            ids(&text, Section::Default, "application/xml"),
            [DESKTOP_ID]
        );
        assert_eq!(ids(&text, Section::Added, "text/csv"), [DESKTOP_ID]);
        let xml = fs::read_to_string(env.user_xml()).unwrap();
        assert!(xml.contains("text/x-matsu-ext-qqq"), "{xml}");
        assert!(
            !xml.contains("matsu-ext-csv") && !xml.contains("matsu-ext-xml"),
            "{xml}"
        );
        assert!(state(&env.dirs, "csv,xml,qqq").unwrap().default);
        apply(&env.dirs, &tools, "csv,xml,qqq", Change::Default(false)).unwrap();
        assert!(
            !fs::read_to_string(env.user_xml())
                .unwrap()
                .contains("<mime-type")
        );
        assert!(!env.read_mimeapps().contains(DESKTOP_ID));
    }

    #[test]
    fn a_type_that_the_package_declares_needs_no_user_xml() {
        let env = Env::new();
        env.install("text/plain;text/x-matsu-ext-rc;");
        env.install_types(&["text/x-matsu-ext-rc"]);
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "rc", Change::Default(true)).unwrap();
        assert!(!env.user_xml().exists());
        assert_eq!(tools.calls.get(), 0);
        let s = state(&env.dirs, "rc").unwrap();
        assert!(s.menu && s.default, "{s:?}");
        let text = env.read_mimeapps();
        assert!(
            ids(&text, Section::Added, "text/x-matsu-ext-rc").is_empty(),
            "{text}"
        );
        // Turning it off leaves the package's types alone.
        apply(&env.dirs, &tools, "rc", Change::Default(false)).unwrap();
        assert!(!state(&env.dirs, "rc").unwrap().default);
        assert_eq!(tools.calls.get(), 0);
    }

    #[test]
    fn a_tar_gz_with_the_desktop_file_but_no_package_xml_gets_the_user_xml() {
        // The `.desktop` file names the own type, but no database knows it.
        let env = Env::new();
        env.install("text/plain;text/x-matsu-ext-rc;");
        let before = state(&env.dirs, "rc").unwrap();
        assert!(!before.menu, "{before:?}");
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "rc", Change::Default(true)).unwrap();
        assert!(env.user_xml().exists());
        assert!(state(&env.dirs, "rc").unwrap().menu);
    }

    #[test]
    fn without_the_desktop_file_turning_on_says_how_to_install_it() {
        let env = Env::new();
        let original = "[Default Applications]\ntext/plain=gedit.desktop;\n";
        env.write_mimeapps(original);
        let error = apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        let message = error.to_string();
        assert!(
            message.contains(DESKTOP_ID) && message.contains("README.txt"),
            "{message}"
        );
        // Nothing was written, and the state says why.
        assert_eq!(env.read_mimeapps(), original);
        assert!(!env.user_xml().exists());
        let s = state(&env.dirs, "txt").unwrap();
        assert!(
            s.available && s.not_installed && !s.menu && !s.default,
            "{s:?}"
        );
        // Turning off works without it (the program may have been removed).
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(false)).unwrap();
        assert_eq!(env.read_mimeapps(), original);
    }

    #[test]
    fn the_desktop_file_of_the_user_is_found_first() {
        let env = Env::new();
        let dir = env.dirs.data_home.join("applications");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(DESKTOP_ID),
            "[Desktop Entry]\nMimeType=text/x-log;\n[Desktop Action x]\nMimeType=text/plain;\n",
        )
        .unwrap();
        env.install("text/plain;");
        // The user's file names `text/x-log` only (and the line of another group does not count).
        assert!(state(&env.dirs, "log").unwrap().menu);
        assert!(!state(&env.dirs, "txt").unwrap().menu);
    }

    #[test]
    fn a_type_with_no_usable_extension_is_not_available() {
        let env = Env::new();
        env.install("text/plain;");
        let s = state(&env.dirs, "ts,rtf,*.log,日本語").unwrap();
        assert!(!s.available && !s.menu && !s.default, "{s:?}");
        apply(
            &env.dirs,
            &Fake::new(false),
            "ts,rtf",
            Change::Default(true),
        )
        .unwrap();
        assert!(!env.mimeapps().exists());
    }

    #[test]
    fn a_symbolic_link_stays_and_the_permissions_are_kept() {
        let env = Env::new();
        env.install(PLAIN);
        let real = env.root.join("dotfiles/mimeapps.list");
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        fs::write(
            &real,
            "[Default Applications]\ntext/html=firefox.desktop;\n",
        )
        .unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
        fs::create_dir_all(&env.dirs.config_home).unwrap();
        std::os::unix::fs::symlink(&real, env.mimeapps()).unwrap();

        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        assert!(
            fs::symlink_metadata(env.mimeapps())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(fs::read_to_string(&real).unwrap().contains(DESKTOP_ID));
        assert_eq!(
            fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o640
        );
        // No temporary file is left behind.
        let left: Vec<_> = fs::read_dir(real.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, [OsString::from("mimeapps.list")]);
    }

    #[test]
    fn a_new_file_is_readable_by_others_like_a_normal_one() {
        let env = Env::new();
        env.install(PLAIN);
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        assert_eq!(
            fs::metadata(env.mimeapps()).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }

    #[test]
    fn a_file_that_is_not_text_is_refused_not_rewritten() {
        let env = Env::new();
        env.install(PLAIN);
        fs::create_dir_all(&env.dirs.config_home).unwrap();
        fs::write(env.mimeapps(), [0xff, 0xfe, 0x00]).unwrap();
        let error = apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(env.mimeapps()).unwrap(), [0xff, 0xfe, 0x00]);
        assert!(state(&env.dirs, "txt").is_err());
    }

    #[test]
    fn the_real_update_mime_database_accepts_the_xml_when_it_is_there() {
        // Needs the program of shared-mime-info; where it is missing (a macOS runner) the test
        // has nothing to check. CI's Linux jobs have it (the GTK libraries need shared-mime-info).
        let probe = Env::new();
        let found = Real.update_mime_database(&probe.root.join("nothing-here"));
        if matches!(found, Ok(false)) {
            eprintln!("update-mime-database is not installed: skipped");
            return;
        }
        let env = Env::new();
        env.install("text/plain;");
        apply(
            &env.dirs,
            &Real,
            "rc,tar.gz,rakefile",
            Change::Default(true),
        )
        .unwrap();
        let s = state(&env.dirs, "rc,tar.gz,rakefile").unwrap();
        assert!(s.menu && s.default && s.inactive.is_empty(), "{s:?}");
        let globs2 = fs::read_to_string(env.dirs.data_home.join("mime/globs2")).unwrap();
        assert!(globs2.contains(":text/x-matsu-ext-rc:*.rc"), "{globs2}");
        assert!(
            globs2.contains(":text/x-matsu-ext-tar.gz:*.tar.gz"),
            "{globs2}"
        );
        apply(
            &env.dirs,
            &Real,
            "rc,tar.gz,rakefile",
            Change::Default(false),
        )
        .unwrap();
        assert!(
            !fs::read_to_string(env.user_xml())
                .unwrap()
                .contains("<mime-type")
        );
        let after = fs::read_to_string(env.dirs.data_home.join("mime/globs2")).unwrap_or_default();
        assert!(!after.contains("x-matsu"), "{after}");
    }

    #[test]
    fn matsu_in_the_removed_associations_makes_the_menu_box_show_not_declared() {
        let env = Env::new();
        env.install(PLAIN);
        // The `.desktop` file names `text/plain`, but the user removed MATSU from the type.
        env.write_mimeapps(&format!(
            "[Removed Associations]\ntext/plain={DESKTOP_ID};\n"
        ));
        let s = state(&env.dirs, "txt").unwrap();
        assert!(s.available && !s.menu, "{s:?}");
        // Another application in the list does not count as MATSU.
        env.write_mimeapps("[Removed Associations]\ntext/plain=other.desktop;\n");
        assert!(state(&env.dirs, "txt").unwrap().menu);
        // Turning on takes it out again.
        env.write_mimeapps(&format!(
            "[Removed Associations]\ntext/plain={DESKTOP_ID};\n"
        ));
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        assert!(state(&env.dirs, "txt").unwrap().menu);
    }

    #[test]
    fn a_second_run_waits_for_the_lock_and_then_says_so() {
        let env = Env::new();
        env.install(PLAIN);
        fs::create_dir_all(&env.dirs.config_home).unwrap();
        // Another process holds the lock (a second open file description: `flock` blocks it, also
        // inside one process).
        let holder = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(env.dirs.config_home.join(".matsu-mimeapps.lock"))
            .unwrap();
        holder.lock().unwrap();
        let started = std::time::Instant::now();
        let error = apply_with(
            &env.dirs,
            &Fake::new(false),
            "txt",
            Change::Default(true),
            std::time::Duration::from_millis(100),
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        assert!(started.elapsed() >= std::time::Duration::from_millis(100));
        assert!(
            !env.mimeapps().exists(),
            "nothing is written without the lock"
        );
        // Released: the same call works.
        drop(holder);
        apply_with(
            &env.dirs,
            &Fake::new(false),
            "txt",
            Change::Default(true),
            std::time::Duration::from_secs(5),
        )
        .unwrap();
        assert!(state(&env.dirs, "txt").unwrap().default);
    }

    #[test]
    fn the_lock_is_free_again_after_a_run() {
        let env = Env::new();
        env.install(PLAIN);
        for on in [true, false, true] {
            apply_with(
                &env.dirs,
                &Fake::new(false),
                "txt",
                Change::Default(on),
                std::time::Duration::from_millis(200),
            )
            .unwrap();
        }
    }

    #[test]
    fn a_program_that_does_not_end_is_killed_at_the_deadline() {
        let started = std::time::Instant::now();
        let mut hang = std::process::Command::new("sleep");
        hang.arg("60");
        let error = run_with_deadline(hang, std::time::Duration::from_millis(200)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        // It was killed, not waited for.
        assert!(started.elapsed() < std::time::Duration::from_secs(30));
    }

    #[test]
    fn a_program_that_writes_much_to_the_error_output_still_ends_well() {
        // 200 000 bytes to the error output: 64 KiB are kept, and the rest is read and dropped, so
        // the program is not killed by a closed pipe.
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "head -c 200000 /dev/zero >&2; exit 0"]);
        let out = run_with_deadline(command, std::time::Duration::from_secs(20)).unwrap();
        assert!(out.status.success(), "{:?}", out.status);
        assert_eq!(out.stderr.len(), 64 * 1024);
    }

    #[test]
    fn a_link_to_a_file_that_does_not_exist_yet_stays_a_link() {
        let env = Env::new();
        env.install(PLAIN);
        let dotfiles = env.root.join("dotfiles");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::create_dir_all(&env.dirs.config_home).unwrap();
        // A relative link, as a dotfiles manager makes it, to a file that is not there yet.
        std::os::unix::fs::symlink("../dotfiles/mimeapps.list", env.mimeapps()).unwrap();
        assert!(!dotfiles.join("mimeapps.list").exists());
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        assert!(
            fs::symlink_metadata(env.mimeapps())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::read_to_string(dotfiles.join("mimeapps.list"))
                .unwrap()
                .contains(DESKTOP_ID)
        );
        assert!(state(&env.dirs, "txt").unwrap().default);
        // A link to a link to a file that is not there yet.
        let second = env.root.join("second");
        fs::create_dir_all(&second).unwrap();
        fs::remove_file(env.mimeapps()).unwrap();
        fs::remove_file(dotfiles.join("mimeapps.list")).unwrap();
        std::os::unix::fs::symlink(second.join("hop.list"), dotfiles.join("hop.list")).unwrap();
        std::os::unix::fs::symlink(dotfiles.join("hop.list"), env.mimeapps()).unwrap();
        apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap();
        assert!(
            fs::symlink_metadata(env.mimeapps())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::symlink_metadata(dotfiles.join("hop.list"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::read_to_string(second.join("hop.list"))
                .unwrap()
                .contains(DESKTOP_ID)
        );
    }

    #[test]
    fn a_link_whose_target_folder_does_not_exist_is_refused_and_kept() {
        let env = Env::new();
        env.install(PLAIN);
        fs::create_dir_all(&env.dirs.config_home).unwrap();
        std::os::unix::fs::symlink("../nowhere/mimeapps.list", env.mimeapps()).unwrap();
        let error = apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains("nowhere"), "{error}");
        // The link is as it was, and nothing was made in its place.
        assert!(
            fs::symlink_metadata(env.mimeapps())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!env.root.join("nowhere").exists());
    }

    #[test]
    fn the_user_xml_may_be_a_link_to_a_file_that_does_not_exist_yet() {
        let env = Env::new();
        env.install("text/plain;");
        let dotfiles = env.root.join("dotfiles");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::create_dir_all(env.user_xml().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(dotfiles.join("types.xml"), env.user_xml()).unwrap();
        apply(&env.dirs, &Fake::new(false), "rc", Change::Default(true)).unwrap();
        assert!(
            fs::symlink_metadata(env.user_xml())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let xml = fs::read_to_string(dotfiles.join("types.xml")).unwrap();
        assert!(xml.contains("text/x-matsu-ext-rc"), "{xml}");
    }

    #[test]
    fn a_grandchild_that_holds_the_error_output_does_not_hold_the_caller() {
        // `sh` ends at once; `sleep` keeps the pipe of the error output open for 3 seconds.
        let started = std::time::Instant::now();
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "sleep 3 & exit 0"]);
        let out = run_with_deadline(command, std::time::Duration::from_secs(20)).unwrap();
        assert!(out.status.success());
        assert_eq!(out.stderr, "");
        // The reader did not deliver in time: the output is missing, not empty.
        assert_eq!(out.stdout, None);
        assert!(started.elapsed() < std::time::Duration::from_millis(2500));
    }

    #[test]
    fn a_program_that_ends_gives_its_status_and_error_output() {
        let mut ok = std::process::Command::new("sh");
        ok.args(["-c", "echo oops >&2; exit 3"]);
        let out = run_with_deadline(ok, std::time::Duration::from_secs(10)).unwrap();
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(out.stderr.trim(), "oops");
        let mut talk = std::process::Command::new("sh");
        talk.args(["-c", "echo answer"]);
        let out = run_with_deadline(talk, std::time::Duration::from_secs(10)).unwrap();
        assert_eq!(out.stdout.as_deref().map(str::trim), Some("answer"));
        let missing = std::process::Command::new("matsu-no-such-program-here");
        let error = run_with_deadline(missing, std::time::Duration::from_secs(1)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    /// A program that answers like `xdg-mime query default`: it prints `answer`.
    fn fake_xdg_mime(dir: &Path, answer: &str, exit: i32) -> PathBuf {
        let path = dir.join("fake-xdg-mime");
        fs::write(&path, format!("#!/bin/sh\necho {answer}\nexit {exit}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// The tools of a test: the fake of `update-mime-database`, and a program in place of `xdg-mime`.
    struct Asked {
        update: Fake,
        xdg_mime: PathBuf,
    }

    impl Tools for Asked {
        fn update_mime_database(&self, dir: &Path) -> io::Result<bool> {
            self.update.update_mime_database(dir)
        }

        fn query_default(&self, mime: &str) -> io::Result<Option<String>> {
            Ok(query_default_with(&self.xdg_mime, mime))
        }
    }

    #[test]
    fn the_answer_of_the_desktop_is_read_from_xdg_mime() {
        let env = Env::new();
        let other = fake_xdg_mime(&env.root, "other.desktop", 0);
        assert_eq!(
            query_default_with(&other, "text/plain"),
            Some("other.desktop".to_owned())
        );
        let none = fake_xdg_mime(&env.root, "", 0);
        assert_eq!(query_default_with(&none, "text/plain"), Some(String::new()));
        // Not there, or failing (it does when it does not know the desktop): no answer.
        assert_eq!(
            query_default_with(&env.root.join("not-here"), "text/plain"),
            None
        );
        let failing = fake_xdg_mime(&env.root, "x", 1);
        assert_eq!(query_default_with(&failing, "text/plain"), None);
    }

    #[test]
    fn an_answer_that_did_not_arrive_is_not_an_empty_answer() {
        let env = Env::new();
        // The program ends at once, a grandchild keeps the pipe of its output open: no answer.
        let path = env.root.join("slow-xdg-mime");
        fs::write(&path, "#!/bin/sh\nsleep 3 &\nexit 0\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let started = std::time::Instant::now();
        assert_eq!(query_default_with(&path, "text/plain"), None);
        assert!(started.elapsed() < std::time::Duration::from_millis(2500));
        // A real empty answer (no application) stays `Some("")`.
        let none = fake_xdg_mime(&env.root, "", 0);
        assert_eq!(query_default_with(&none, "text/plain"), Some(String::new()));
        // Nothing is told for an answer that is missing.
        struct Missing;
        impl Tools for Missing {
            fn update_mime_database(&self, _dir: &Path) -> io::Result<bool> {
                Ok(true)
            }
        }
        env.install(PLAIN);
        let applied = apply(&env.dirs, &Missing, "txt", Change::Default(true)).unwrap();
        assert!(applied.other_default.is_empty());
    }

    #[test]
    fn after_a_write_the_answers_that_are_not_matsu_are_handed_back() {
        let env = Env::new();
        env.install(PLAIN);
        // The desktop says another application: every type of the type list is named once.
        let tools = Asked {
            update: Fake::new(false),
            xdg_mime: fake_xdg_mime(&env.root, "other.desktop", 0),
        };
        let applied = apply(&env.dirs, &tools, "txt,log,TXT", Change::Default(true)).unwrap();
        assert_eq!(
            applied.other_default,
            [
                ("text/plain".to_owned(), "other.desktop".to_owned()),
                ("text/x-log".to_owned(), "other.desktop".to_owned())
            ]
        );
        // The write itself was made all the same: MATSU's own file names MATSU.
        assert!(state(&env.dirs, "txt,log").unwrap().default);
        // The desktop says MATSU: nothing to tell.
        let tools = Asked {
            update: Fake::new(false),
            xdg_mime: fake_xdg_mime(&env.root, DESKTOP_ID, 0),
        };
        assert!(
            apply(&env.dirs, &tools, "txt", Change::Default(true))
                .unwrap()
                .other_default
                .is_empty()
        );
        // No `xdg-mime`: nothing extra.
        let tools = Asked {
            update: Fake::new(false),
            xdg_mime: env.root.join("not-here"),
        };
        assert!(
            apply(&env.dirs, &tools, "txt", Change::Default(true))
                .unwrap()
                .other_default
                .is_empty()
        );
        // Turning off asks nothing.
        let tools = Asked {
            update: Fake::new(false),
            xdg_mime: fake_xdg_mime(&env.root, "other.desktop", 0),
        };
        assert!(
            apply(&env.dirs, &tools, "txt", Change::Default(false))
                .unwrap()
                .other_default
                .is_empty()
        );
    }

    #[test]
    fn the_user_xml_is_never_unlinked_when_its_last_type_goes() {
        let env = Env::new();
        env.install("text/plain;");
        let dotfiles = env.root.join("dotfiles");
        fs::create_dir_all(&dotfiles).unwrap();
        fs::write(dotfiles.join("types.xml"), "").unwrap();
        fs::create_dir_all(env.user_xml().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(dotfiles.join("types.xml"), env.user_xml()).unwrap();
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "rc", Change::Default(true)).unwrap();
        assert!(
            fs::read_to_string(dotfiles.join("types.xml"))
                .unwrap()
                .contains("matsu-ext-rc")
        );
        assert_eq!(tools.calls.get(), 1);
        apply(&env.dirs, &tools, "rc", Change::Default(false)).unwrap();
        // The link is still a link, its target is an empty `<mime-info>`, and the database was told.
        assert!(
            fs::symlink_metadata(env.user_xml())
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let xml = fs::read_to_string(dotfiles.join("types.xml")).unwrap();
        assert!(
            xml.contains("<mime-info") && !xml.contains("<mime-type"),
            "{xml}"
        );
        assert_eq!(tools.calls.get(), 2);
        // Turned on again, the type comes back into the same file.
        apply(&env.dirs, &tools, "rc", Change::Default(true)).unwrap();
        assert!(
            fs::read_to_string(dotfiles.join("types.xml"))
                .unwrap()
                .contains("matsu-ext-rc")
        );
    }

    #[test]
    fn a_hidden_desktop_file_is_not_installed() {
        let env = Env::new();
        env.install(PLAIN);
        assert!(!state(&env.dirs, "txt").unwrap().not_installed);
        // The user's own file with `Hidden=true` deletes the application of the system.
        let user_apps = env.dirs.data_home.join("applications");
        fs::create_dir_all(&user_apps).unwrap();
        fs::write(
            user_apps.join(DESKTOP_ID),
            "[Desktop Entry]\nType=Application\nHidden=true\nMimeType=text/plain;\n",
        )
        .unwrap();
        let s = state(&env.dirs, "txt").unwrap();
        assert!(s.not_installed && !s.menu && !s.default, "{s:?}");
        let error = apply(&env.dirs, &Fake::new(false), "txt", Change::Default(true)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        // `Hidden=false` is a file like any other, and `Hidden` of another group does not count.
        fs::write(
            user_apps.join(DESKTOP_ID),
            "[Desktop Entry]\nHidden=false\nMimeType=text/plain;\n[Desktop Action x]\nHidden=true\n",
        )
        .unwrap();
        assert!(!state(&env.dirs, "txt").unwrap().not_installed);
        // A hidden file of the system alone is not installed either.
        fs::remove_file(user_apps.join(DESKTOP_ID)).unwrap();
        fs::write(
            env.root.join("share/applications").join(DESKTOP_ID),
            "[Desktop Entry]\nHidden=true\n",
        )
        .unwrap();
        assert!(state(&env.dirs, "txt").unwrap().not_installed);
    }

    #[test]
    fn the_state_comes_from_the_own_file_only() {
        let env = Env::new();
        env.install(PLAIN);
        let tools = Fake::new(false);
        apply(&env.dirs, &tools, "txt", Change::Default(true)).unwrap();
        // Files of the desktop and of the system are not read: they cannot change the state.
        fs::write(
            env.dirs.config_home.join("gnome-mimeapps.list"),
            "[Default Applications]\ntext/plain=other.desktop;\n",
        )
        .unwrap();
        let s = state(&env.dirs, "txt").unwrap();
        assert!(s.default && s.menu, "{s:?}");
    }

    /// How many times each `globs2` file was read by `f` (on this thread).
    fn globs2_reads(f: impl FnOnce()) -> Vec<(PathBuf, usize)> {
        use super::super::system::READS;
        READS.with_borrow_mut(Vec::clear);
        f();
        let mut counts: Vec<(PathBuf, usize)> = Vec::new();
        for path in READS.with_borrow(Clone::clone) {
            if path.file_name().is_some_and(|n| n == "globs2") {
                match counts.iter_mut().find(|(p, _)| *p == path) {
                    Some((_, n)) => *n += 1,
                    None => counts.push((path, 1)),
                }
            }
        }
        counts
    }

    #[test]
    fn one_call_reads_each_mime_file_once() {
        let env = Env::new();
        env.install("text/plain;");
        let tools = Fake::new(false);
        // Several own types (none is in a database), so that a read per type would show.
        let exts = "rc,xyz1,xyz2,xyz3";
        let reads = globs2_reads(|| {
            apply(&env.dirs, &tools, exts, Change::Default(true)).unwrap();
        });
        assert!(!reads.is_empty());
        assert!(reads.iter().all(|(_, n)| *n == 1), "{reads:?}");
        let reads = globs2_reads(|| {
            state(&env.dirs, exts).unwrap();
        });
        assert!(!reads.is_empty());
        assert!(reads.iter().all(|(_, n)| *n == 1), "{reads:?}");
        let reads = globs2_reads(|| {
            apply(&env.dirs, &tools, exts, Change::Default(false)).unwrap();
        });
        assert!(reads.iter().all(|(_, n)| *n == 1), "{reads:?}");
    }
}

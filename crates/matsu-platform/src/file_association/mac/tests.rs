//! The table of types, the plist, and the flows over a fake workspace. The only test that asks the
//! real system is the macOS one at the end; it reads and never changes a default. The tests that
//! touch paths are `the_packaging_files_are_what_the_code_says` and
//! `the_script_takes_the_declaration_from_the_file` (files of the repository); the fake workspace
//! uses made-up application paths that are never looked up on the disk.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::logic::{ContentType, Done, Workspace, app_bundle_of, apply, state};
use super::uti_map::{BASE_TYPES, SKIPPED, STANDARD, Uti, bundle_id, plist_fragment, uti_of};
use crate::file_association::{CancelFlag, CancelOnDrop, Change, Ext, TypeOutcome, extensions_of};

fn ext(token: &str) -> Ext {
    Ext::from_token(token).unwrap()
}

/// Every extension of the default type list, each once, sorted.
fn default_extensions() -> Vec<Ext> {
    let types = matsu_config::settings::DocumentTypes::builtin();
    let mut all: Vec<Ext> = types
        .iter()
        .flat_map(|t| extensions_of(&t.type_exts))
        .collect();
    all.sort();
    all.dedup();
    all
}

// --- the table ---

/// The identifiers that the system declares, as Apple writes them in "System-declared uniform
/// type identifiers" (https://developer.apple.com/documentation/uniformtypeidentifiers/system-declared-uniform-type-identifiers)
/// and in the `UTType` constants (`.plainText`, `.cSource`, `.cPlusPlusSource`,
/// `.cHeader`, `.cPlusPlusHeader`, `.javaScript`, `.json`, `.html`, `.xml`, `.yaml`,
/// `.pythonScript`, `.rubyScript`, `.perlScript`, `.phpScript`, `.shellScript`, `.bashScript`,
/// `.zshScript`), `com.sun.java-source` (Java source), `net.daringfireball.markdown` (Markdown,
/// which macOS declares), and `com.apple.log`, `public.css`, `public.pascal-source`, which the
/// macOS test below found on the CI runner (macOS 15). Every identifier of
/// [`STANDARD`] must be spelled as one of these.
const SYSTEM_IDENTIFIERS: &[&str] = &[
    "com.apple.log",
    "com.netscape.javascript-source",
    "com.sun.java-source",
    "net.daringfireball.markdown",
    "public.bash-script",
    "public.c-header",
    "public.c-plus-plus-header",
    "public.c-plus-plus-source",
    "public.c-source",
    "public.css",
    "public.html",
    "public.json",
    "public.pascal-source",
    "public.perl-script",
    "public.php-script",
    "public.plain-text",
    "public.python-script",
    "public.ruby-script",
    "public.shell-script",
    "public.xml",
    "public.yaml",
    "public.zsh-script",
];

#[test]
fn every_standard_type_is_spelled_as_the_system_declares_it() {
    for (e, uti) in STANDARD {
        assert!(SYSTEM_IDENTIFIERS.contains(uti), "{e}: {uti}");
    }
    // The base types of the plist are system types as well.
    for uti in BASE_TYPES {
        assert!(uti.starts_with("public."), "{uti}");
    }
}

#[test]
fn the_standard_table_is_sorted_has_no_repeat_and_no_skipped_extension() {
    assert!(STANDARD.windows(2).all(|w| w[0].0 < w[1].0), "{STANDARD:?}");
    for (e, _) in STANDARD {
        assert_eq!(*e, e.to_lowercase());
        assert!(!SKIPPED.contains(e), "{e}");
    }
}

#[test]
fn the_skipped_extensions_are_those_of_linux() {
    let mut mac = SKIPPED.to_vec();
    let mut linux = super::super::xdg::mime_map::SKIPPED.to_vec();
    mac.sort_unstable();
    linux.sort_unstable();
    assert_eq!(mac, linux);
}

#[test]
fn an_extension_gets_a_system_type_a_type_of_its_own_or_none() {
    assert_eq!(uti_of(&ext("txt")), Some(Uti::System("public.plain-text")));
    assert_eq!(uti_of(&ext("TXT")), Some(Uti::System("public.plain-text")));
    assert_eq!(
        uti_of(&ext("cpp")),
        Some(Uti::System("public.c-plus-plus-source"))
    );
    assert_eq!(
        uti_of(&ext("1st")),
        Some(Uti::Own(
            "io.github.stofu5678.matsu-editor.ext.1st".to_owned()
        ))
    );
    // Left out: the extension of a type that is not text, or a document of other programs.
    for skipped in SKIPPED {
        assert_eq!(uti_of(&ext(skipped)), None, "{skipped}");
    }
    // A name that a UTI cannot hold: `_`, `+`, a dot inside (several parts), a dash at its end.
    for token in ["a_b", "x+y", "tar.gz", "a-", "-a", "é"] {
        assert_eq!(uti_of(&ext(token)), None, "{token}");
    }
    assert_eq!(uti_of(&ext(&"a".repeat(41))), None);
    assert!(uti_of(&ext(&"a".repeat(40))).is_some());
}

#[test]
fn the_default_list_has_every_extension_in_one_of_three_places() {
    let mut own = 0;
    for e in default_extensions() {
        match uti_of(&e) {
            Some(Uti::System(id)) => assert!(SYSTEM_IDENTIFIERS.contains(&id), "{e:?}"),
            Some(Uti::Own(id)) => {
                own += 1;
                assert!(id.starts_with(bundle_id()), "{id}");
                assert!(
                    id.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'),
                    "{id}"
                );
            }
            None => assert!(
                SKIPPED.contains(&e.as_str())
                    || e.as_str().chars().any(|c| !c.is_ascii_alphanumeric()),
                "{e:?} has no type and is not skipped on purpose"
            ),
        }
    }
    // The default list has dozens of extensions the system has no type for.
    assert!(own > 20, "{own}");
}

// --- the plist ---

/// The names of the types in the `<string>` elements that follow `key` (one array).
fn strings_after<'a>(xml: &'a str, key: &str) -> Vec<&'a str> {
    let start = xml.find(&format!("<key>{key}</key>")).unwrap();
    let rest = &xml[start..];
    let end = rest.find("</array>").unwrap();
    rest[..end]
        .split("<string>")
        .skip(1)
        .map(|s| s.split("</string>").next().unwrap())
        .collect()
}

#[test]
fn the_imported_declarations_cover_exactly_the_default_extensions_without_a_system_type() {
    let exts = default_extensions();
    let xml = plist_fragment(&exts);
    let wanted: Vec<String> = {
        let mut own: Vec<String> = exts
            .iter()
            .filter_map(|e| match uti_of(e)? {
                Uti::Own(id) => Some(id),
                Uti::System(_) => None,
            })
            .collect();
        own.sort();
        own.dedup();
        own
    };
    // The declarations (identifier and extension tag), one for each.
    let imported = &xml[xml.find("<key>UTImportedTypeDeclarations</key>").unwrap()..];
    let declared: Vec<&str> = imported
        .split("<key>UTTypeIdentifier</key><string>")
        .skip(1)
        .map(|s| s.split("</string>").next().unwrap())
        .collect();
    assert_eq!(declared, wanted);
    let tags: Vec<&str> = imported
        .split("<key>public.filename-extension</key><array><string>")
        .skip(1)
        .map(|s| s.split("</string>").next().unwrap())
        .collect();
    let mut from_ids: Vec<&str> = wanted
        .iter()
        .map(|id| id.rsplit_once(".ext.").unwrap().1)
        .collect();
    from_ids.sort_unstable();
    assert_eq!(tags, from_ids);
    // Each one is a kind of plain text, so that every program that shows text can show it.
    assert_eq!(
        imported
            .matches("<array><string>public.plain-text</string></array>")
            .count(),
        wanted.len()
    );
    // No type of the system, and none of the skipped extensions, is declared by MATSU.
    for id in &declared {
        assert!(
            id.starts_with("io.github.stofu5678.matsu-editor.ext."),
            "{id}"
        );
    }
    for skipped in SKIPPED {
        assert!(
            !declared
                .iter()
                .any(|id| id.ends_with(&format!(".ext.{skipped}")))
        );
    }
}

#[test]
fn the_document_type_lists_the_system_types_and_the_declared_ones() {
    let exts = default_extensions();
    let xml = plist_fragment(&exts);
    let listed = strings_after(&xml, "LSItemContentTypes");
    // The base types first, as the plist always had them, then the others, each once.
    assert_eq!(listed[..2], BASE_TYPES);
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), listed.len(), "a type is listed twice");
    for e in &exts {
        if let Some(uti) = uti_of(e) {
            let id = match &uti {
                Uti::System(id) => *id,
                Uti::Own(id) => id.as_str(),
            };
            assert!(listed.contains(&id), "{id}");
        }
    }
    // It only declares: the rank is Alternate, so nothing becomes the default by installing.
    assert!(xml.contains("<key>LSHandlerRank</key><string>Alternate</string>"));
    assert!(!xml.contains("<string>Owner</string>") && !xml.contains("<string>Default</string>"));
}

/// The tags of the text are closed in the order they were opened (what `plutil -lint` needs for
/// the XML; the script runs the real one on a Mac).
fn tags_balance(xml: &str) -> bool {
    let mut stack: Vec<&str> = Vec::new();
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        let Some(len) = rest[open..].find('>') else {
            return false;
        };
        let tag = &rest[open + 1..open + len];
        rest = &rest[open + len + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            if stack.pop() != Some(name) {
                return false;
            }
        } else if !tag.ends_with('/') && !tag.starts_with('?') && !tag.starts_with('!') {
            stack.push(tag.split(' ').next().unwrap());
        }
    }
    stack.is_empty()
}

#[test]
fn the_plist_text_is_well_formed() {
    let xml = plist_fragment(&default_extensions());
    assert!(tags_balance(&format!("<dict>\n{xml}</dict>")));
    // Keys and values alternate: every `<key>` is followed by a value on the same line or the next.
    assert_eq!(xml.matches("<key>").count(), xml.matches("</key>").count());
    assert!(!xml.contains('&'), "no character that needs an escape");
}

fn repository_file(relative: &str) -> (PathBuf, String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    (path, text)
}

/// `packaging/macos/document-types.plist` is made from the code. Run the test with
/// `MATSU_WRITE_PACKAGING=1` to write it.
#[test]
fn the_packaging_files_are_what_the_code_says() {
    let xml = plist_fragment(&default_extensions());
    if std::env::var_os("MATSU_WRITE_PACKAGING").is_some() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/macos/document-types.plist");
        std::fs::write(path, &xml).unwrap();
        return;
    }
    let (_, current) = repository_file("packaging/macos/document-types.plist");
    assert_eq!(current, xml, "run with MATSU_WRITE_PACKAGING=1");
}

#[test]
fn the_script_takes_the_declaration_from_the_file() {
    let (_, script) = repository_file("scripts/package-mac-app.sh");
    // The file is spliced in; the script does not list a document type of its own as well.
    assert!(
        script.contains("packaging/macos/document-types.plist"),
        "the script"
    );
    assert_eq!(
        script.matches("<key>CFBundleDocumentTypes</key>").count(),
        0
    );
    assert_eq!(
        script
            .matches("<key>UTImportedTypeDeclarations</key>")
            .count(),
        0
    );
    // The identifier of the app is the one the own types are named after.
    assert!(script.contains(&format!(
        "<key>CFBundleIdentifier</key><string>{}</string>",
        bundle_id()
    )));
}

// --- the flows, over a fake workspace ---

const MATSU: &str = "/Applications/MATSU Editor.app";
const OTHER: &str = "/System/Applications/TextEdit.app";

#[derive(Clone, Copy)]
enum Answer {
    /// Makes MATSU the default and says so.
    Accept,
    /// The system refuses with this message.
    Refuse,
    /// Says "done" but the default stays (the user cancelled the confirmation).
    DoneButUnchanged,
    /// Never calls back.
    Silent,
    /// Keeps the way to answer alive and never answers (a user who does not decide).
    Hold,
}

struct Fake {
    bundle: Option<PathBuf>,
    /// extension -> its type.
    types: HashMap<&'static str, ContentType>,
    defaults: Arc<Mutex<HashMap<String, PathBuf>>>,
    can_open: Vec<&'static str>,
    answer: Answer,
    asked: Mutex<Vec<String>>,
    /// The ways to answer that were kept (`Answer::Hold`).
    held: Mutex<Vec<Done>>,
    new_enough: bool,
}

fn text(id: &str) -> ContentType {
    ContentType {
        identifier: id.to_owned(),
        is_text: true,
    }
}

impl Fake {
    fn new(answer: Answer) -> Self {
        let mut types = HashMap::new();
        types.insert("txt", text("public.plain-text"));
        types.insert("log", text("public.log"));
        types.insert("c", text("public.c-source"));
        types.insert("h", text("public.c-header"));
        types.insert("1st", text("io.github.stofu5678.matsu-editor.ext.1st"));
        // Nobody declares it (a dynamic type), and a type that is not text.
        types.insert(
            "zzz",
            ContentType {
                identifier: "dyn.age81g".to_owned(),
                is_text: false,
            },
        );
        types.insert(
            "mp4",
            ContentType {
                identifier: "public.mpeg-4".to_owned(),
                is_text: false,
            },
        );
        let defaults = HashMap::from([
            ("public.plain-text".to_owned(), PathBuf::from(OTHER)),
            ("public.log".to_owned(), PathBuf::from(OTHER)),
            ("public.c-source".to_owned(), PathBuf::from(MATSU)),
        ]);
        Self {
            bundle: Some(PathBuf::from(MATSU)),
            types,
            defaults: Arc::new(Mutex::new(defaults)),
            can_open: vec![
                "public.plain-text",
                "public.log",
                "public.c-source",
                "public.c-header",
            ],
            answer,
            asked: Mutex::new(Vec::new()),
            held: Mutex::new(Vec::new()),
            new_enough: true,
        }
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Workspace for Fake {
    fn check(&self) -> io::Result<()> {
        if self.new_enough {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::Unsupported, "macOS 12"))
        }
    }

    fn bundle(&self) -> Option<PathBuf> {
        self.bundle.clone()
    }

    fn content_type(&self, ext: &Ext) -> Option<ContentType> {
        self.types.get(ext.as_str()).cloned()
    }

    fn default_app(&self, type_id: &str) -> Option<PathBuf> {
        self.defaults.lock().unwrap().get(type_id).cloned()
    }

    fn apps_for(&self, type_id: &str) -> Vec<PathBuf> {
        if self.can_open.contains(&type_id) {
            vec![PathBuf::from(OTHER), PathBuf::from(MATSU)]
        } else {
            vec![PathBuf::from(OTHER)]
        }
    }

    fn set_default(&self, app: &Path, type_id: &str, done: Done) {
        self.asked.lock().unwrap().push(type_id.to_owned());
        match self.answer {
            Answer::Accept => {
                self.defaults
                    .lock()
                    .unwrap()
                    .insert(type_id.to_owned(), app.to_path_buf());
                done(Ok(()));
            }
            Answer::Refuse => done(Err("The user declined the change".to_owned())),
            Answer::DoneButUnchanged => done(Ok(())),
            Answer::Silent => drop(done),
            Answer::Hold => self.held.lock().unwrap().push(done),
        }
    }
}

const SHORT: Duration = Duration::from_millis(200);

fn outcomes(fake: &Fake, exts: &str) -> Vec<(String, Option<String>)> {
    apply(
        fake,
        exts,
        Change::Default(true),
        SHORT,
        &CancelFlag::default(),
    )
    .unwrap()
    .outcomes
    .into_iter()
    .map(|TypeOutcome { name, error }| (name, error))
    .collect()
}

#[test]
fn the_state_is_what_the_system_answers() {
    let fake = Fake::new(Answer::Accept);
    // `txt` and `log` open with another app; MATSU can open them, so the menu item is there.
    let s = state(&fake, "txt,log").unwrap();
    assert!(s.available && s.menu && !s.default && !s.not_installed);
    assert_eq!(
        s.other_default,
        [
            ("public.plain-text".to_owned(), "TextEdit".to_owned()),
            ("public.log".to_owned(), "TextEdit".to_owned())
        ]
    );
    // `c` is MATSU's already; `h` has no default (nothing opens it).
    let s = state(&fake, "c").unwrap();
    assert!(s.menu && s.default && s.other_default.is_empty());
    let s = state(&fake, "c,h").unwrap();
    assert!(s.menu && !s.default);
    assert_eq!(
        s.other_default,
        [("public.c-header".to_owned(), String::new())]
    );
    // A type MATSU does not declare (an own type not in the plist yet) is not "declared".
    let s = state(&fake, "1st").unwrap();
    assert!(s.available && !s.menu);
}

#[test]
fn what_cannot_have_a_type_makes_the_box_grey() {
    let fake = Fake::new(Answer::Accept);
    // Skipped extensions, a type that is not text, nothing at all.
    for exts in ["", "ts,rtf", "mp4", "zzz", "ts,mp4"] {
        let s = state(&fake, exts).unwrap();
        assert!(!s.available && !s.menu && !s.default, "{exts:?}");
    }
    // One usable extension among them is enough, and the others do not count in the answer.
    let s = state(&fake, "ts,mp4,c").unwrap();
    assert!(s.available && s.default);
}

#[test]
fn the_extensions_that_share_a_type_are_asked_once() {
    let fake = Fake::new(Answer::Accept);
    let out = outcomes(&fake, "txt,TXT");
    assert_eq!(out, [("public.plain-text".to_owned(), None)]);
    assert_eq!(fake.asked(), ["public.plain-text"]);
}

#[test]
fn turning_it_on_when_all_are_done_says_so_for_every_type() {
    let fake = Fake::new(Answer::Accept);
    let out = outcomes(&fake, "txt,log,c");
    // `c` was MATSU's: not asked again, still reported as done.
    assert_eq!(fake.asked(), ["public.plain-text", "public.log"]);
    assert_eq!(
        out,
        [
            ("public.c-source".to_owned(), None),
            ("public.plain-text".to_owned(), None),
            ("public.log".to_owned(), None),
        ]
    );
    let s = state(&fake, "txt,log,c").unwrap();
    assert!(s.default && s.other_default.is_empty());
}

#[test]
fn a_refused_type_is_told_with_the_systems_message_and_the_others_still_go_through() {
    let fake = Fake::new(Answer::Refuse);
    let out = outcomes(&fake, "c,txt");
    assert_eq!(out[0], ("public.c-source".to_owned(), None));
    assert_eq!(
        out[1],
        (
            "public.plain-text".to_owned(),
            Some("The user declined the change".to_owned())
        )
    );
    // The state did not change.
    assert!(!state(&fake, "txt").unwrap().default);
}

#[test]
fn all_failing_is_a_report_and_not_an_error() {
    let fake = Fake::new(Answer::Refuse);
    let out = outcomes(&fake, "txt,log");
    assert_eq!(out.len(), 2);
    assert!(out.iter().all(|(_, error)| error.is_some()));
}

#[test]
fn an_answer_that_does_not_come_is_given_up_after_the_time_limit() {
    let fake = Fake::new(Answer::Silent);
    let started = std::time::Instant::now();
    let out = outcomes(&fake, "txt");
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(out[0].0, "public.plain-text");
    assert!(
        out[0].1.as_deref().unwrap().contains("no answer"),
        "{out:?}"
    );
}

#[test]
fn a_done_that_did_not_change_the_default_is_told_with_the_answer_of_the_system() {
    let fake = Fake::new(Answer::DoneButUnchanged);
    let out = outcomes(&fake, "txt");
    let error = out[0].1.as_deref().unwrap();
    assert!(error.contains("TextEdit"), "{error}");
}

#[test]
fn an_extension_the_system_has_no_text_type_for_is_reported_by_its_name() {
    let fake = Fake::new(Answer::Accept);
    let out = outcomes(&fake, "txt,zzz");
    assert_eq!(out[0], ("public.plain-text".to_owned(), None));
    assert_eq!(out[1].0, ".zzz");
    assert!(out[1].1.is_some());
    // Nothing was asked for it.
    assert_eq!(fake.asked(), ["public.plain-text"]);
}

#[test]
fn off_and_the_menu_item_are_not_things_this_os_does() {
    let fake = Fake::new(Answer::Accept);
    for change in [
        Change::Default(false),
        Change::Menu(true),
        Change::Menu(false),
    ] {
        let error = apply(&fake, "txt", change, SHORT, &CancelFlag::default()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
    }
    assert!(fake.asked().is_empty());
}

#[test]
fn without_an_app_bundle_or_a_new_enough_macos_nothing_is_written() {
    let mut fake = Fake::new(Answer::Accept);
    fake.bundle = None;
    let s = state(&fake, "txt").unwrap();
    // Not an app: grey (nothing can be done), with the note that says to start the `.app`.
    assert!(!s.available && s.not_installed && !s.default && !s.menu);
    assert!(
        apply(
            &fake,
            "txt",
            Change::Default(true),
            SHORT,
            &CancelFlag::default()
        )
        .is_err()
    );
    assert!(fake.asked().is_empty());
    let mut old = Fake::new(Answer::Accept);
    old.new_enough = false;
    assert!(state(&old, "txt").is_err());
    assert!(
        apply(
            &old,
            "txt",
            Change::Default(true),
            SHORT,
            &CancelFlag::default()
        )
        .is_err()
    );
}

#[test]
fn the_owner_ending_the_wait_frees_the_worker_long_before_the_time_limit() {
    // A system that never answers, a limit of an hour, and an owner that goes away at once.
    let fake = Fake::new(Answer::Hold);
    let owner = CancelOnDrop::new();
    let flag = owner.flag();
    let worker = std::thread::spawn(move || {
        let started = std::time::Instant::now();
        let result = apply(
            &fake,
            "txt",
            Change::Default(true),
            Duration::from_secs(3600),
            &flag,
        );
        (result, started.elapsed())
    });
    // Let the worker reach its wait first.
    std::thread::sleep(Duration::from_millis(300));
    drop(owner);
    let (result, elapsed) = worker.join().unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
    assert!(elapsed < Duration::from_secs(30), "{elapsed:?}");
}

#[test]
fn the_bundle_is_found_from_the_path_of_the_program() {
    assert_eq!(
        app_bundle_of(Path::new(
            "/Applications/MATSU Editor.app/Contents/MacOS/matsu"
        )),
        Some(PathBuf::from("/Applications/MATSU Editor.app"))
    );
    // A program that is not inside an app (cargo run), or in another folder of one.
    assert_eq!(app_bundle_of(Path::new("/work/target/debug/matsu")), None);
    assert_eq!(
        app_bundle_of(Path::new("/Applications/X.app/Contents/Resources/matsu")),
        None
    );
    assert_eq!(app_bundle_of(Path::new("matsu")), None);
}

// --- the real system (macOS only) ---

/// What the system answers for plain text, without changing anything: the call returns, the type
/// is what it should be, and a test program (not inside an app) is told so. The defaults of the
/// machine are never changed here.
#[cfg(target_os = "macos")]
#[test]
fn the_real_system_answers_for_plain_text() {
    use super::real::Real;
    Real.check().unwrap();
    let txt = Real.content_type(&ext("txt")).unwrap();
    assert_eq!(txt.identifier, "public.plain-text");
    assert!(txt.is_text);
    // A path or nothing, both are answers; it must not panic or fail.
    let _ = Real.default_app("public.plain-text");
    assert!(!Real.apps_for("public.plain-text").is_empty());
    assert_eq!(Real.bundle(), None, "a test binary is not an app");
    let s = state(&Real, "txt").unwrap();
    assert!(!s.available && s.not_installed);
}

/// The table says what the system says (it only asks, and changes nothing, so CI runs it on every
/// push). Two things are checked, and the failure lists every case:
///
/// * each extension of [`STANDARD`] has, on this macOS, the type the table names;
/// * each extension of the default list that the table does not have (so that MATSU declares a
///   type of its own for it) has no type of the system: a type that macOS already has must be
///   listed in `STANDARD` instead (`system id, conforms to public.text` is printed for it).
#[cfg(target_os = "macos")]
#[test]
fn the_system_agrees_with_the_table() {
    use super::real::Real;
    let mut wrong = Vec::new();
    for (e, uti) in STANDARD {
        let found = Real.content_type(&ext(e)).map(|t| t.identifier);
        if found.as_deref() != Some(*uti) {
            wrong.push(format!("{e}: table {uti}, system {found:?}"));
        }
    }
    let mut clash = Vec::new();
    for e in default_extensions() {
        if let Some(Uti::Own(own)) = uti_of(&e)
            && let Some(t) = Real.content_type(&e)
            && !t.identifier.starts_with("dyn.")
        {
            clash.push(format!(
                "{}: system has {} (text: {}), MATSU would declare {own}",
                e.as_str(),
                t.identifier,
                t.is_text
            ));
        }
    }
    assert!(
        wrong.is_empty() && clash.is_empty(),
        "table disagrees with the system: {wrong:#?}\nown types that clash: {clash:#?}"
    );
}

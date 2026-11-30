//! From the extensions of the type list to the types of macOS (Uniform Type Identifiers, UTIs),
//! and the part of `Info.plist` that declares them (`packaging/macos/document-types.plist`, made
//! from here and checked by a test).
//!
//! The shape is the one of Linux (`xdg::mime_map`), where macOS allows it:
//!
//! * A token of a type's extension list is an extension, as on Windows and Linux. Whole file names
//!   (`.bashrc`) are not associated.
//! * [`STANDARD`] is the table of extensions that the system itself has a type for. The package
//!   lists these types in `LSItemContentTypes` and declares nothing of its own for them.
//! * Every other extension of the default list gets one type of MATSU's own,
//!   `io.github.stofu5678.matsu-editor.ext.<ext>`, which is a kind of `public.plain-text`, in
//!   `UTImportedTypeDeclarations` (the user decided on M1 + M2 on 2026-11-29). One type per
//!   extension, so that making MATSU the default for a type never takes over another extension.
//! * [`SKIPPED`] is left out, for the reasons in the table (the same list as on Linux, and a test
//!   keeps the two lists equal).
//!
//! What is different from Linux: the declaration is in the app (`Info.plist`), so the types of
//! MATSU's own are part of the package and not written when the user presses the box; and a UTI
//! name may hold only letters, digits, `-` and `.`, so a token with `_` or `+` that has no system
//! type (and a token of several parts, `tar.gz`, which the filename-extension tag cannot hold) is
//! skipped as well.
//!
//! The table was written from Apple's list of system-declared types
//! (<https://developer.apple.com/documentation/uniformtypeidentifiers/system-declared-uniform-type-identifiers>
//! and the `UTType` constants of the same framework). It was not checked on a Mac while it was
//! written: the test `the_system_agrees_with_the_table` (ignored; run it on a Mac with
//! `cargo test -p matsu-platform --lib -- --ignored the_system_agrees`) asks the system.

#[cfg(test)]
use std::collections::BTreeSet;
#[cfg(test)]
use std::fmt::Write as _;

use crate::file_association::Ext;

/// The start of the identifier of a type of MATSU's own: the identifier of the app
/// (`CFBundleIdentifier` in `scripts/package-mac-app.sh`), `.ext.` and the extension. The one
/// place the identifier is written; the tests derive the app's identifier from it.
const OWN_PREFIX: &str = "io.github.stofu5678.matsu-editor.ext.";

/// The identifier of the app, which the own types are named after.
#[cfg(test)]
pub(crate) fn bundle_id() -> &'static str {
    OWN_PREFIX.strip_suffix(".ext.").unwrap_or(OWN_PREFIX)
}

/// The types that the `Info.plist` always lists (what it has listed since the bundle was first
/// made): all plain text, and all source code.
#[cfg(test)]
pub(crate) const BASE_TYPES: [&str; 2] = ["public.plain-text", "public.source-code"];

/// The type of an extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Uti {
    /// A type of the system.
    System(&'static str),
    /// A type of MATSU's own, declared in `Info.plist`.
    Own(String),
}

/// Extension to the type of the system, sorted by the extension (searched by bisection). Only
/// extensions for which the system has a type; one that is not sure is left out, and gets a type of
/// MATSU's own. The test `the_system_agrees_with_the_table` asks the real system on macOS (CI runs
/// it on every push): it corrected `log` (`com.apple.log`, not `public.log`), took out `asm` (no
/// type) and added `css`, `jav`, `mjs`, `pas` and `shtml`, which the system has types for.
pub(crate) const STANDARD: &[(&str, &str)] = &[
    ("bash", "public.bash-script"),
    ("c", "public.c-source"),
    ("c++", "public.c-plus-plus-source"),
    ("cc", "public.c-plus-plus-source"),
    ("cp", "public.c-plus-plus-source"),
    ("cpp", "public.c-plus-plus-source"),
    ("css", "public.css"),
    ("cxx", "public.c-plus-plus-source"),
    ("h", "public.c-header"),
    ("h++", "public.c-plus-plus-header"),
    ("hh", "public.c-plus-plus-header"),
    ("hp", "public.c-plus-plus-header"),
    ("hpp", "public.c-plus-plus-header"),
    ("htm", "public.html"),
    ("html", "public.html"),
    ("hxx", "public.c-plus-plus-header"),
    ("jav", "com.sun.java-source"),
    ("java", "com.sun.java-source"),
    ("js", "com.netscape.javascript-source"),
    ("json", "public.json"),
    ("log", "com.apple.log"),
    ("markdown", "net.daringfireball.markdown"),
    ("md", "net.daringfireball.markdown"),
    ("mjs", "com.netscape.javascript-source"),
    ("pas", "public.pascal-source"),
    ("php", "public.php-script"),
    ("pl", "public.perl-script"),
    ("py", "public.python-script"),
    ("rb", "public.ruby-script"),
    ("sh", "public.shell-script"),
    ("shtml", "public.html"),
    ("txt", "public.plain-text"),
    ("xml", "public.xml"),
    ("yaml", "public.yaml"),
    ("yml", "public.yaml"),
    ("zsh", "public.zsh-script"),
];

/// Extensions that get no type, for the same reasons as on Linux (`xdg::mime_map::SKIPPED`; a test
/// keeps the lists equal):
///
/// * `ts`, `vb`, `pm`: the extension belongs to a type that is not text as well (video, a ROM, a
///   PageMaker file), and which one a file gets is up to the system.
/// * `ps`, `rtf`: documents that other programs show; making MATSU their default would take the
///   files from the viewers.
/// * `pls`, `toc`, `kwd`: not source text (a playlist, a CD layout, a zip).
/// * `mts`, `tsx`, `sqlite3`: the system has a type that is not text.
pub(crate) const SKIPPED: &[&str] = &[
    "ts", "vb", "pm", "ps", "rtf", "pls", "toc", "kwd", "mts", "tsx", "sqlite3",
];

/// Can the token be the name part of a type of MATSU's own? A UTI holds letters, digits, `-` and
/// `.` only; the extension tag holds one part, so no `.` either. 1 to 40 characters, no `-` at the
/// ends.
fn own_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= 40
        && !token.starts_with('-')
        && !token.ends_with('-')
        && token
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The type of `ext` that the tables give it, or `None` when it is left out ([`SKIPPED`]) or cannot
/// be a type name.
pub(crate) fn uti_of(ext: &Ext) -> Option<Uti> {
    let token = ext.as_str();
    if SKIPPED.contains(&token) {
        return None;
    }
    if let Ok(i) = STANDARD.binary_search_by_key(&token, |&(e, _)| e) {
        return Some(Uti::System(STANDARD[i].1));
    }
    own_token(token).then(|| Uti::Own(format!("{OWN_PREFIX}{token}")))
}

/// Can the extension be asked about at run time? The tables say yes ([`uti_of`]); the system then
/// answers which type it has.
pub(crate) fn is_candidate(ext: &Ext) -> bool {
    uti_of(ext).is_some()
}

/// The part of `Info.plist` that declares the types, for the extensions `exts` (any order, repeats
/// do not matter): `CFBundleDocumentTypes` and `UTImportedTypeDeclarations`. It is spliced into
/// the plist by `scripts/package-mac-app.sh`, two spaces in, like the other keys. Only the test
/// that writes `packaging/macos/document-types.plist` calls it, as on Linux (the package is made
/// from the file, not from the code).
#[cfg(test)]
pub(crate) fn plist_fragment(exts: &[Ext]) -> String {
    let mut system: BTreeSet<&str> = BTreeSet::new();
    let mut own: BTreeSet<String> = BTreeSet::new();
    for uti in exts.iter().filter_map(uti_of) {
        match uti {
            Uti::System(id) => {
                system.insert(id);
            }
            Uti::Own(id) => {
                own.insert(id);
            }
        }
    }
    // The base types stay first; a system type that is one of them is not listed twice.
    system.retain(|id| !BASE_TYPES.contains(id));
    let listed = BASE_TYPES
        .iter()
        .copied()
        .chain(system.iter().copied())
        .chain(own.iter().map(String::as_str));
    // Writing to a `String` cannot fail.
    let mut xml = String::from(
        "  <key>CFBundleDocumentTypes</key>\n  <array>\n    <dict>\n\
         \x20     <key>CFBundleTypeName</key><string>Text</string>\n\
         \x20     <key>CFBundleTypeRole</key><string>Editor</string>\n\
         \x20     <key>LSHandlerRank</key><string>Alternate</string>\n\
         \x20     <key>LSItemContentTypes</key>\n      <array>\n",
    );
    for id in listed {
        let _ = writeln!(xml, "        <string>{id}</string>");
    }
    xml.push_str("      </array>\n    </dict>\n  </array>\n");
    xml.push_str("  <key>UTImportedTypeDeclarations</key>\n  <array>\n");
    for id in &own {
        let token = id.strip_prefix(OWN_PREFIX).unwrap_or(id);
        let _ = write!(
            xml,
            "    <dict>\n\
             \x20     <key>UTTypeIdentifier</key><string>{id}</string>\n\
             \x20     <key>UTTypeDescription</key><string>.{token} file</string>\n\
             \x20     <key>UTTypeConformsTo</key><array><string>public.plain-text</string></array>\n\
             \x20     <key>UTTypeTagSpecification</key>\n\
             \x20     <dict>\n\
             \x20       <key>public.filename-extension</key><array><string>{token}</string></array>\n\
             \x20     </dict>\n\
             \x20   </dict>\n"
        );
    }
    xml.push_str("  </array>\n");
    xml
}

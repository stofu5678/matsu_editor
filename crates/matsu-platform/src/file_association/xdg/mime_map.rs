//! From the extensions of the type list to MIME types (the freedesktop.org shared-mime-info
//! specification), and the XML that declares the types shared-mime-info does not have.
//!
//! A token of a type's extension list matches a file when it is the whole file name or the text
//! after the last `.` (`is_file_name_match` in `matsu-config`); the globs below say the same.
//!
//! Three kinds of extension:
//!
//! * [`Mime::Standard`]: shared-mime-info has the type and the glob is not shared with a type of
//!   another kind of file (the table [`STANDARD`]; the types were checked against shared-mime-info
//!   2.4 `freedesktop.org.xml`). The `.desktop` file names it, the XML does not.
//! * [`Mime::Own`]: shared-mime-info has no type for the extension. MATSU declares one type per
//!   extension, `text/x-matsu-ext-<ext>` (a file name that starts with a dot, such as `.bashrc`:
//!   `text/x-matsu-file-<name>`), which is a kind of `text/plain`, with the XML below. One type per
//!   extension, so that making MATSU the default for a type of the list never takes over an
//!   extension of another type.
//! * `None`: left out, see [`SKIPPED`].

use std::fmt::Write as _;

use crate::file_association::Ext;

/// The MIME type of an extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mime {
    /// A type of shared-mime-info.
    Standard(&'static str),
    /// A type of MATSU, declared by [`packages_xml`].
    Own(OwnType),
}

/// A type that MATSU declares for one extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OwnType {
    name: String,
    /// What the user sees as the comment of the type.
    comment: String,
    /// The patterns the file name has to match.
    globs: Vec<String>,
}

impl Mime {
    /// The name of the type, for `mimeapps.list` and the `.desktop` file.
    pub(crate) fn name(&self) -> &str {
        match self {
            Mime::Standard(name) => name,
            Mime::Own(own) => &own.name,
        }
    }
}

/// Extension to the type of shared-mime-info, sorted by the extension (searched by bisection).
///
/// Only the types of plain text files: an extension is here when shared-mime-info maps the glob to
/// one type, or to one type that wins by its weight (`html`, `py`), and the files are text.
/// (`c` is the C type: `text/x-c++src` owns only the capital `*.C`.)
pub(super) const STANDARD: &[(&str, &str)] = &[
    ("awk", "application/x-awk"),
    ("bas", "text/x-basic"),
    ("bat", "application/x-bat"),
    ("bib", "text/x-bibtex"),
    ("c", "text/x-csrc"),
    ("c++", "text/x-c++src"),
    ("cbl", "text/x-cobol"),
    ("cc", "text/x-c++src"),
    ("cls", "text/x-tex"),
    ("cob", "text/x-cobol"),
    ("cpp", "text/x-c++src"),
    ("css", "text/css"),
    ("cxx", "text/x-c++src"),
    ("go", "text/x-go"),
    ("h", "text/x-chdr"),
    ("h++", "text/x-c++hdr"),
    ("hh", "text/x-c++hdr"),
    ("hp", "text/x-c++hdr"),
    ("hpp", "text/x-c++hdr"),
    ("htm", "text/html"),
    ("html", "text/html"),
    ("hxx", "text/x-c++hdr"),
    ("java", "text/x-java"),
    ("js", "text/javascript"),
    ("json", "application/json"),
    ("log", "text/x-log"),
    ("ltx", "text/x-tex"),
    ("markdown", "text/markdown"),
    ("md", "text/markdown"),
    ("mjs", "text/javascript"),
    ("pas", "text/x-pascal"),
    ("pl", "application/x-perl"),
    ("py", "text/x-python"),
    ("rb", "application/x-ruby"),
    ("rs", "text/rust"),
    ("sh", "application/x-shellscript"),
    ("sql", "application/sql"),
    ("sty", "text/x-tex"),
    ("tex", "text/x-tex"),
    ("txt", "text/plain"),
    ("yaml", "application/yaml"),
    ("yml", "application/yaml"),
];

/// Extensions of the default type list that get no MIME type. A type of the list that has only
/// such extensions is grey in the dialog on Linux; one that has others skips these.
///
/// * `ts`, `vb`, `pm`: shared-mime-info maps the glob to two types of the same weight, one of them
///   not text (`video/mp2t` for `*.ts`, `application/x-virtual-boy-rom` for `*.vb`,
///   `application/x-pagemaker` for `*.pm`). Which one a file gets is up to the database, and
///   claiming the extension could take video files.
/// * `ps`, `rtf`: the types are documents that other programs show (`application/postscript`,
///   `application/rtf`); making MATSU their default would take the files from the viewers.
/// * `pls`, `toc`, `kwd`: the types are not source text (`audio/x-scpls`,
///   `application/x-cdrdao-toc`, `application/x-kword`, a zip).
/// * `mts`, `tsx`, `sqlite3`: shared-mime-info has a type for the glob already, and it is not
///   text (`video/mp2t`, `application/x-tiled-tsx`, `application/vnd.sqlite3`): a type of MATSU's
///   own next to it would be the same ambiguity as for `ts`.
///
/// Every extension that gets a type of MATSU's own was checked against `globs2` of shared-mime-info
/// 2.4 (the whole default type list): these three were the only ones with a type there.
const SKIPPED: &[&str] = &[
    "ts", "vb", "pm", "ps", "rtf", "pls", "toc", "kwd", "mts", "tsx", "sqlite3",
];

/// Can the name be part of a MIME type? (`[a-z0-9_+.-]`, 1 to 40 characters.)
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_+.-".contains(&b))
}

/// The MIME type of `ext`, or `None` when it is left out ([`SKIPPED`]) or cannot be a type name
/// (letters outside `a-z`, and the like).
pub(crate) fn mime_of(ext: &Ext) -> Option<Mime> {
    let token = ext.as_str();
    if SKIPPED.contains(&token) {
        return None;
    }
    if let Ok(i) = STANDARD.binary_search_by_key(&token, |&(e, _)| e) {
        return Some(Mime::Standard(STANDARD[i].1));
    }
    if let Some(name) = token.strip_prefix('.') {
        // A file name (`.bashrc`): the whole name matches, never `*.bashrc`.
        if !plain_name(name) || name.starts_with('.') {
            return None;
        }
        return Some(Mime::Own(OwnType {
            name: format!("text/x-matsu-file-{name}"),
            comment: format!("{token} file"),
            globs: vec![token.to_owned()],
        }));
    }
    if !plain_name(token) {
        return None;
    }
    // The token is the extension, or the whole file name (`Rakefile`): `is_file_name_match`. A token
    // with a dot inside (`foo.bar`) cannot be the text after the last dot, so it only matches the
    // whole name: `*.foo.bar` would also match `other.foo.bar`, which MATSU does not.
    let globs = if token.contains('.') {
        vec![token.to_owned()]
    } else {
        vec![format!("*.{token}"), token.to_owned()]
    };
    Some(Mime::Own(OwnType {
        name: format!("text/x-matsu-ext-{token}"),
        comment: format!(".{token} file"),
        globs,
    }))
}

/// The XML of shared-mime-info (`<data dir>/mime/packages/*.xml`) for the own types among
/// `mimes`, sorted and without repeats. A type of shared-mime-info has no XML.
pub(crate) fn packages_xml<'a>(mimes: impl IntoIterator<Item = &'a Mime>) -> String {
    let mut own: Vec<&OwnType> = mimes
        .into_iter()
        .filter_map(|m| match m {
            Mime::Own(own) => Some(own),
            Mime::Standard(_) => None,
        })
        .collect();
    own.sort();
    own.dedup();
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n",
    );
    for t in own {
        // Writing to a `String` cannot fail.
        let _ = writeln!(xml, "  <mime-type type=\"{}\">", t.name);
        let _ = writeln!(xml, "    <comment>{}</comment>", t.comment);
        let _ = writeln!(xml, "    <sub-class-of type=\"text/plain\"/>");
        for glob in &t.globs {
            let _ = writeln!(xml, "    <glob pattern=\"{glob}\"/>");
        }
        let _ = writeln!(xml, "  </mime-type>");
    }
    xml.push_str("</mime-info>\n");
    xml
}

/// The names of the types that [`packages_xml`] wrote in `xml`, in order. Only for the XML that
/// MATSU wrote itself (one `<mime-type type="...">` per line).
pub(crate) fn own_type_names(xml: &str) -> Vec<String> {
    xml.lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("<mime-type type=\"")?;
            Some(rest.split('"').next()?.to_owned())
        })
        .collect()
}

/// The own type of that name (the inverse of the naming in [`mime_of`]), or `None` for a name that
/// is not one of MATSU's. How the user XML is read back.
pub(crate) fn own_type_by_name(name: &str) -> Option<Mime> {
    let token = if let Some(token) = name.strip_prefix("text/x-matsu-ext-") {
        token.to_owned()
    } else {
        format!(".{}", name.strip_prefix("text/x-matsu-file-")?)
    };
    let mime = mime_of(&Ext::from_token(&token)?)?;
    (mime.name() == name && matches!(mime, Mime::Own(_))).then_some(mime)
}

/// The extensions of a type of the list that have a MIME type, each once, with it.
pub(crate) fn mimes_of(type_exts: &str) -> Vec<(Ext, Mime)> {
    crate::file_association::extensions_of(type_exts)
        .into_iter()
        .filter_map(|ext| mime_of(&ext).map(|mime| (ext, mime)))
        .collect()
}

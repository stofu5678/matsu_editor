//! From the extensions of the type list to MIME types (the freedesktop.org shared-mime-info
//! specification), and the XML that declares the types shared-mime-info does not have.
//!
//! A token of a type's extension list is an extension here, as on Windows (`RegistExt` of Sakura
//! makes `.<token>`, and the registry never holds a whole file name): the glob is `*.<token>`,
//! and a token with a dot inside (`tar.gz`) is the extension of several parts, `*.tar.gz`. MATSU
//! never writes, or looks up, a literal whole file name: whole names (`Makefile`, `.bashrc`) are
//! not associated on Linux, and the type list of MATSU still opens them by its own rule
//! (`is_file_name_match`). A token that starts with a dot, or that cannot form a glob, is
//! skipped like the extensions of [`SKIPPED`].
//!
//! Four kinds of extension:
//!
//! * [`Mime::Standard`]: shared-mime-info has the type and the glob is not shared with a type of
//!   another kind of file (the table [`STANDARD`]; the types were checked against shared-mime-info
//!   2.4 `freedesktop.org.xml`). The `.desktop` file of the package names these types, and only
//!   these: the package declares no type of its own (it must not change what opens a file).
//! * [`Mime::Known`]: an extension that the user added to a type, which is not in the table, and
//!   that the installed database (`globs2`) maps to one text type already (`csv`, `xml`).
//! * [`Mime::Own`]: nobody has a type for the extension (the table of the default list was checked
//!   against `globs2` of shared-mime-info 2.4, and a user's extension against the installed one).
//!   MATSU declares one type per extension, `text/x-matsu-ext-<ext>`, which is a kind of
//!   `text/plain`, with the XML below, **only for the user** (`$XDG_DATA_HOME/mime/packages`), when the user turns the
//!   association on. One type per extension, so that making MATSU the default for a type of the
//!   list never takes over an extension of another type.
//! * `None`: left out, see [`SKIPPED`], or the installed database gives the extension more than
//!   one type or a type that is not text.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::file_association::Ext;

/// The MIME type of an extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mime {
    /// A type of shared-mime-info.
    Standard(&'static str),
    /// The one text type that the installed database has for the extension.
    Known(String),
    /// A type of MATSU, declared by [`packages_xml`].
    Own(OwnType),
}

/// A type that MATSU declares for one extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OwnType {
    /// The extension (lower case, valid by `valid_extension`). Everything else is derived from it.
    ext: String,
}

impl OwnType {
    /// The name of the type.
    fn name(&self) -> String {
        format!("text/x-matsu-ext-{}", self.ext)
    }

    /// What the user sees as the comment of the type.
    fn comment(&self) -> String {
        format!(".{} file", self.ext)
    }

    /// The one pattern the file name has to match.
    fn glob(&self) -> String {
        format!("*.{}", self.ext)
    }
}

impl Mime {
    /// The name of the type, for `mimeapps.list` and the `.desktop` file.
    pub(crate) fn name(&self) -> Cow<'_, str> {
        match self {
            Mime::Standard(name) => Cow::Borrowed(name),
            Mime::Known(name) => Cow::Borrowed(name),
            Mime::Own(own) => Cow::Owned(own.name()),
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
/// Tokens that are not extensions are skipped too (no type, no glob): a token that starts with a
/// dot (`.bashrc`, `.zshrc`, `.profile`: whole file names), or that cannot form the glob
/// `*.<token>` (non-ASCII letters, a space, `a..b`, a dot at its end, more than 40 characters).
///
/// Every extension that gets a type of MATSU's own was checked against `globs2` of shared-mime-info
/// 2.4 (the whole default type list): these three were the only ones with a type there.
pub(crate) const SKIPPED: &[&str] = &[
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

/// Can the token be an extension of MATSU's own type? `plain_name`, without a dot at its start
/// or its end and without an empty part (`a..b`): it must form the glob `*.<token>`.
fn valid_extension(token: &str) -> bool {
    plain_name(token) && !token.split('.').any(str::is_empty)
}

/// The types of the installed MIME databases (`globs2`): which types a glob has. Types of MATSU's
/// own (`text/x-matsu-`) are left out: they are what MATSU itself wrote.
#[derive(Debug, Default)]
pub(crate) struct MimeDb {
    /// Every pattern with its type. A pattern that is not case sensitive is kept in lower case.
    patterns: Vec<Pattern>,
    /// Every type name of the user's `globs2`, MATSU's own included.
    user_names: BTreeSet<String>,
    /// Every type name of the `globs2` of the system, MATSU's own included.
    system_names: BTreeSet<String>,
}

#[derive(Debug)]
struct Pattern {
    /// Lower case, unless the line has the flag `cs` (the case of the pattern matters). Kept as
    /// characters, so that a match does not collect them again.
    glob: Vec<char>,
    mime: String,
}

impl MimeDb {
    /// From the text of the user's `globs2` and the texts of the system's
    /// (`weight:type:pattern[:flags]` per line). Each text is read once, for the patterns and for
    /// the names of the types.
    pub(crate) fn from_globs2_files<'a>(
        user: &str,
        system: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        let mut db = Self::default();
        db.read(user, true);
        for text in system {
            db.read(text, false);
        }
        db
    }

    /// From the texts of some `globs2` files, all taken as the system's.
    #[cfg(test)]
    pub(crate) fn from_globs2<'a>(texts: impl IntoIterator<Item = &'a str>) -> Self {
        Self::from_globs2_files("", texts)
    }

    fn read(&mut self, text: &str, is_user: bool) {
        for line in text.lines() {
            if line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(4, ':');
            let (Some(_weight), Some(mime), Some(glob)) =
                (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let names = if is_user {
                &mut self.user_names
            } else {
                &mut self.system_names
            };
            if !names.contains(mime) {
                names.insert(mime.to_owned());
            }
            if mime.starts_with("text/x-matsu-") {
                continue;
            }
            let case_sensitive = parts
                .next()
                .is_some_and(|flags| flags.split(',').any(|f| f == "cs"));
            let glob = if case_sensitive {
                glob.chars().collect()
            } else {
                glob.to_lowercase().chars().collect()
            };
            self.patterns.push(Pattern {
                glob,
                mime: mime.to_owned(),
            });
        }
    }

    /// Is the type in the compiled database of the user (`globs2`)?
    #[cfg(any(target_os = "linux", all(test, unix)))]
    pub(crate) fn in_user(&self, mime: &str) -> bool {
        self.user_names.contains(mime)
    }

    /// Does a database of the system (`<data dir>/mime/globs2`, which the package's XML and
    /// `update-mime-database` make) know the type?
    #[cfg(any(target_os = "linux", all(test, unix)))]
    pub(crate) fn in_system(&self, mime: &str) -> bool {
        self.system_names.contains(mime)
    }

    /// The types that a file of the extension `token` already has: the types of every pattern that
    /// matches a probe name, a stem that no pattern names, a dot and the token (`matsu-probe.rs`),
    /// so that `*.rs`, a set such as `*.[rs]`, and the other globs all count. The case of the token
    /// is lower (as `Ext` has it), so a pattern with the flag `cs` and capitals (`*.C`) does not
    /// match `.c`.
    fn types_of(&self, token: &str) -> BTreeSet<&str> {
        let probe: Vec<char> = format!("matsu-probe.{token}").chars().collect();
        self.patterns
            .iter()
            .filter(|p| glob_match_chars(&p.glob, &probe))
            .map(|p| p.mime.as_str())
            .collect()
    }
}

/// Does the glob of shared-mime-info (`*`, `?`, `[abc]`, `[a-z]`, `[!x]`) match the whole of
/// `text`? The caller makes the case the same, where the case does not matter.
#[cfg(test)]
pub(super) fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    glob_match_chars(&p, &t)
}

/// [`glob_match`] on characters that the caller has collected (once for a pattern, once for a
/// probe, not for every pair).
fn glob_match_chars(p: &[char], t: &[char]) -> bool {
    fn go(p: &[char], t: &[char]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some('*') => (0..=t.len()).any(|skip| go(&p[1..], &t[skip..])),
            Some('?') => !t.is_empty() && go(&p[1..], &t[1..]),
            Some('[') => {
                let Some(close) = p.iter().skip(2).position(|&c| c == ']').map(|i| i + 2) else {
                    // Not a set: a plain `[`.
                    return t.first() == Some(&'[') && go(&p[1..], &t[1..]);
                };
                let Some(&c) = t.first() else {
                    return false;
                };
                let set = &p[1..close];
                let (negated, set) = match set.first() {
                    Some('!' | '^') => (true, &set[1..]),
                    _ => (false, set),
                };
                let mut hit = false;
                let mut i = 0;
                while i < set.len() {
                    if i + 2 < set.len() && set[i + 1] == '-' {
                        hit |= set[i] <= c && c <= set[i + 2];
                        i += 3;
                    } else {
                        hit |= set[i] == c;
                        i += 1;
                    }
                }
                hit != negated && go(&p[close + 1..], &t[1..])
            }
            Some(&literal) => t.first() == Some(&literal) && go(&p[1..], &t[1..]),
        }
    }
    go(p, t)
}

/// Is the type one of text files (that MATSU may be offered for, and made the default of)?
fn text_like(mime: &str) -> bool {
    mime.starts_with("text/")
        || mime.ends_with("+xml")
        || mime.ends_with("+json")
        || matches!(
            mime,
            "application/json"
                | "application/xml"
                | "application/yaml"
                | "application/x-yaml"
                | "application/toml"
                | "application/sql"
                | "application/javascript"
                | "application/x-shellscript"
                | "application/x-perl"
                | "application/x-ruby"
                | "application/x-awk"
                | "application/x-bat"
                | "application/x-php"
        )
}

/// The MIME type of `ext` from the tables only (no installed database): what the package and
/// the tar.gz can say without knowing the system.
pub(crate) fn mime_of(ext: &Ext) -> Option<Mime> {
    mime_of_in(ext, None)
}

/// The MIME type of `ext`, or `None` when it is left out ([`SKIPPED`]), cannot be a type name
/// (letters outside `a-z`, and the like), or the installed database `db` gives it a type that is
/// not text or more than one type. An extension that is not in the tables and that `db` has a
/// text type for gets that type ([`Mime::Known`]); only an extension that `db` does not know gets a
/// type of MATSU's own.
pub(crate) fn mime_of_in(ext: &Ext, db: Option<&MimeDb>) -> Option<Mime> {
    let token = ext.as_str();
    if SKIPPED.contains(&token) {
        return None;
    }
    if let Ok(i) = STANDARD.binary_search_by_key(&token, |&(e, _)| e) {
        return Some(Mime::Standard(STANDARD[i].1));
    }
    // A token that starts with a dot (a whole file name such as `.bashrc`), or that cannot form the
    // glob `*.<token>`, is skipped.
    if !valid_extension(token) {
        return None;
    }
    if let Some(db) = db {
        let types = db.types_of(token);
        // An extension of several parts (`tar.gz`) that some pattern matches already (`*.gz`) is
        // that pattern's: a type of its own, or the type of the pattern as the default of all of
        // its files, would both be wrong.
        if token.contains('.') && !types.is_empty() {
            return None;
        }
        match types.len() {
            0 => {}
            1 => {
                let only = types.into_iter().next()?;
                return text_like(only).then(|| Mime::Known(only.to_owned()));
            }
            // Which one a file gets is up to the database: the same ambiguity as `ts`.
            _ => return None,
        }
    }
    Some(Mime::Own(OwnType {
        ext: token.to_owned(),
    }))
}

/// The XML of shared-mime-info (`<data dir>/mime/packages/*.xml`) for the own types among
/// `mimes`, sorted and without repeats. A type of shared-mime-info has no XML.
pub(crate) fn packages_xml<'a>(mimes: impl IntoIterator<Item = &'a Mime>) -> String {
    let mut own: Vec<&OwnType> = mimes
        .into_iter()
        .filter_map(|m| match m {
            Mime::Own(own) => Some(own),
            Mime::Standard(_) | Mime::Known(_) => None,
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
        let _ = writeln!(xml, "  <mime-type type=\"{}\">", t.name());
        let _ = writeln!(xml, "    <comment>{}</comment>", t.comment());
        let _ = writeln!(xml, "    <sub-class-of type=\"text/plain\"/>");
        let _ = writeln!(xml, "    <glob pattern=\"{}\"/>", t.glob());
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
    let token = name.strip_prefix("text/x-matsu-ext-")?;
    let mime = mime_of(&Ext::from_token(token)?)?;
    (mime.name() == name && matches!(mime, Mime::Own(_))).then_some(mime)
}

/// The extensions of a type of the list that have a MIME type from the tables, each once, with
/// it (for the files of the packages; the tests make them from this).
#[cfg(test)]
pub(crate) fn mimes_of(type_exts: &str) -> Vec<(Ext, Mime)> {
    mimes_of_in(type_exts, None)
}

/// The extensions of a type of the list that have a MIME type, each once, with it; the installed
/// database `db` says what a user's extension already has.
pub(crate) fn mimes_of_in(type_exts: &str, db: Option<&MimeDb>) -> Vec<(Ext, Mime)> {
    crate::file_association::extensions_of(type_exts)
        .into_iter()
        .filter_map(|ext| mime_of_in(&ext, db).map(|mime| (ext, mime)))
        .collect()
}

//! Editing `mimeapps.list` as text (the freedesktop.org MIME applications specification,
//! `mime-apps/latest/file.html`).
//!
//! The file is a key file: sections `[Default Applications]`, `[Added Associations]` and
//! `[Removed Associations]`, in each lines `mime/type=app.desktop;other.desktop;`. An edit changes
//! only the line of the one MIME type it is about (or adds it): every other line, the comments, the
//! blank lines, the order, the other applications in the same list and the line endings stay as
//! they are. A file that an edit does not change comes back byte for byte.

/// A section of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    /// The application that opens the type; the first one of the list that exists is used.
    Default,
    /// Applications associated with the type besides what their `.desktop` file says.
    Added,
    /// Applications that must not be associated with the type.
    Removed,
}

impl Section {
    fn header(self) -> &'static str {
        match self {
            Section::Default => "Default Applications",
            Section::Added => "Added Associations",
            Section::Removed => "Removed Associations",
        }
    }
}

/// What to do with an application in the list of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    /// Put it in the list. In `Default` it goes first (the others stay behind it, as fall backs);
    /// in the other sections it goes last. A list that has it already is left as it is, except
    /// that `Default` moves it to the front.
    Add,
    /// Take it out of the list, and the line when nothing else is on it.
    Remove,
}

/// One line of the file, split into the text and its line ending.
struct Line<'a> {
    text: &'a str,
    eol: &'a str,
}

fn lines(text: &str) -> Vec<Line<'_>> {
    text.split_inclusive('\n')
        .map(|raw| {
            let body = raw.trim_end_matches(['\r', '\n']);
            Line {
                text: body,
                eol: &raw[body.len()..],
            }
        })
        .collect()
}

/// The name of the section that `text` opens, if it is a header line.
fn header_of(text: &str) -> Option<&str> {
    let t = text.trim();
    t.strip_prefix('[')?.strip_suffix(']')
}

/// For a line `key=value` (not a comment): the key, trimmed, and the byte index after the `=`.
fn key_of(text: &str) -> Option<(&str, usize)> {
    let t = text.trim_start();
    if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let eq = text.find('=')?;
    Some((text[..eq].trim(), eq + 1))
}

/// The applications of a value `a.desktop;b.desktop;`, without the empty ones.
fn ids_of(value: &str) -> Vec<&str> {
    value
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

fn join(ids: &[&str]) -> String {
    let mut out = ids.join(";");
    out.push(';');
    out
}

/// The indexes of the lines of `mime` in `section`.
fn matches(lines: &[Line<'_>], section: Section, mime: &str) -> Vec<usize> {
    let mut current = false;
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(name) = header_of(line.text) {
            current = name == section.header();
        } else if current && key_of(line.text).is_some_and(|(key, _)| key == mime) {
            found.push(i);
        }
    }
    found
}

/// The applications on the (first) line of `mime` in `section`, in order.
pub(crate) fn ids(text: &str, section: Section, mime: &str) -> Vec<String> {
    let lines = lines(text);
    matches(&lines, section, mime)
        .first()
        .and_then(|&i| key_of(lines[i].text).map(|(_, after)| &lines[i].text[after..]))
        .map(|value| ids_of(value).into_iter().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The line ending the file uses: that of its first line (`\n` for a file without a line).
fn eol_of(lines: &[Line<'_>]) -> &'static str {
    match lines.iter().find(|l| !l.eol.is_empty()) {
        Some(l) if l.eol == "\r\n" => "\r\n",
        _ => "\n",
    }
}

/// `text` with `id` added to or removed from the list of `mime` in `section`.
pub(crate) fn edit(text: &str, section: Section, mime: &str, id: &str, op: Edit) -> String {
    let lines = lines(text);
    let eol = eol_of(&lines);
    let found = matches(&lines, section, mime);

    // The new text of the lines, or `None` for a line that is deleted.
    let mut new_lines: Vec<Option<String>> = lines
        .iter()
        .map(|l| Some(format!("{}{}", l.text, l.eol)))
        .collect();
    let mut changed = false;

    match op {
        Edit::Remove => {
            for &i in &found {
                let Some((_, after)) = key_of(lines[i].text) else {
                    continue;
                };
                let old = ids_of(&lines[i].text[after..]);
                let kept: Vec<&str> = old.iter().copied().filter(|&x| x != id).collect();
                if kept.len() == old.len() {
                    continue;
                }
                changed = true;
                new_lines[i] = if kept.is_empty() {
                    None
                } else {
                    Some(format!(
                        "{}{}{}",
                        &lines[i].text[..after],
                        join(&kept),
                        lines[i].eol
                    ))
                };
            }
        }
        Edit::Add => {
            if let Some(&i) = found.first() {
                let (_, after) = key_of(lines[i].text).unwrap_or(("", lines[i].text.len()));
                let old = ids_of(&lines[i].text[after..]);
                let new: Vec<&str> = if section == Section::Default {
                    std::iter::once(id)
                        .chain(old.iter().copied().filter(|&x| x != id))
                        .collect()
                } else if old.contains(&id) {
                    old.clone()
                } else {
                    old.iter().copied().chain(std::iter::once(id)).collect()
                };
                if new != old {
                    changed = true;
                    new_lines[i] = Some(format!(
                        "{}{}{}",
                        &lines[i].text[..after],
                        join(&new),
                        lines[i].eol
                    ));
                }
            } else {
                return insert(&lines, section, eol, &format!("{mime}={id};"));
            }
        }
    }
    if !changed {
        return text.to_owned();
    }
    if op == Edit::Remove {
        drop_emptied_sections(&lines, &mut new_lines, section);
    }
    new_lines.into_iter().flatten().collect()
}

/// After a removal: a section of `section` that the removal emptied (only blank lines are left,
/// and a line of it was deleted) goes away with its header, so that the file is as it was before
/// MATSU added the section. When that section is the last one, the blank line that
/// [`insert`] put before it goes too.
fn drop_emptied_sections(lines: &[Line<'_>], new_lines: &mut [Option<String>], section: Section) {
    let headers: Vec<usize> = (0..lines.len())
        .filter(|&i| header_of(lines[i].text).is_some())
        .collect();
    for (n, &h) in headers.iter().enumerate() {
        if header_of(lines[h].text) != Some(section.header()) {
            continue;
        }
        let end = headers.get(n + 1).copied().unwrap_or(lines.len());
        let range = h + 1..end;
        let emptied = range.clone().any(|i| new_lines[i].is_none());
        let only_blank = range
            .clone()
            .all(|i| new_lines[i].as_ref().is_none_or(|l| l.trim().is_empty()));
        if !(emptied && only_blank) {
            continue;
        }
        for line in &mut new_lines[h..end] {
            *line = None;
        }
        if end == lines.len()
            && h > 0
            && new_lines[h - 1]
                .as_ref()
                .is_some_and(|l| l.trim().is_empty())
        {
            new_lines[h - 1] = None;
        }
    }
}

/// `text` with the line `entry` at the end of `section` (which is added at the end of the file
/// when it is not there).
fn insert(lines: &[Line<'_>], section: Section, eol: &str, entry: &str) -> String {
    // The line after the last line of the section that is not blank.
    let mut current = false;
    let mut at = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(name) = header_of(line.text) {
            current = name == section.header();
            if current {
                at = Some(i + 1);
            }
        } else if current && !line.text.trim().is_empty() {
            at = Some(i + 1);
        }
    }
    let mut out = String::new();
    match at {
        Some(at) => {
            for (i, line) in lines.iter().enumerate() {
                out.push_str(line.text);
                // The line before the new one needs a line ending.
                out.push_str(if line.eol.is_empty() && i + 1 == at {
                    eol
                } else {
                    line.eol
                });
                if i + 1 == at {
                    out.push_str(entry);
                    out.push_str(eol);
                }
            }
        }
        None => {
            for line in lines {
                out.push_str(line.text);
                out.push_str(if line.eol.is_empty() { eol } else { line.eol });
            }
            if lines.last().is_some_and(|l| !l.text.trim().is_empty()) {
                out.push_str(eol);
            }
            out.push('[');
            out.push_str(section.header());
            out.push(']');
            out.push_str(eol);
            out.push_str(entry);
            out.push_str(eol);
        }
    }
    out
}

//! The check of the English help against the Japanese one (ADR-0037). The Japanese pages are the source; this finds
//! what a translation lost and which translation is out of date. Whether the meaning is right, only a reader can tell.
//!
//! - The first line of an English page holds the mark of the Japanese page it was made from ([`mark`]).
//! - Both pages have the same structure: headings, rows of tables, list items, code blocks, explicit ids, links.
//! - The code words of the Japanese page (keys, setting keys, function names) are on the English one.
//! - For a name of the screen that the Japanese page quotes in 「」, the name on the English screen
//!   (`crates/matsu-i18n/locales/`) is on the English page.
//! - Once there is an English `SUMMARY.md`, the two books have the same pages in the same order ([`check_book`]).

use crate::help_links::{self, Lines, Page, options};
use crate::help_shared::strip_html;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, LinkType, Parser, Tag, TagEnd};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The table of contents, which is no page.
pub const SUMMARY: &str = "SUMMARY.md";

/// The heading of the section that the English pages leave out: where the statements of the page come from.
const EVIDENCE: &str = "根拠";

/// The names of keys that the Japanese pages write as Sakura does, and the English ones as the keyboards do.
const KEYS: [(&str, &str); 4] = [
    ("BkSp", "Backspace"),
    ("End(Help)", "End"),
    ("PgUp(RollDn)", "PgUp"),
    ("PgDn(RollUp)", "PgDn"),
];

/// What the check found on the pages.
#[derive(Default)]
pub struct Found {
    /// What fails the check, one line each.
    pub problems: Vec<String>,
    /// What only a reader can judge, one line each.
    pub notes: Vec<String>,
}

/// The text with `\n` as its line ends, whatever the checkout made of them.
fn unix_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The part of a Japanese page that is translated: everything before its evidence section, with one line end.
fn body(ja: &str) -> String {
    let ja = unix_lines(ja);
    let end = evidence(&ja).unwrap_or(ja.len());
    format!("{}\n", ja[..end].trim_end())
}

/// Where the evidence section starts: at the heading of level 2 whose whole text is [`EVIDENCE`].
fn evidence(ja: &str) -> Option<usize> {
    let mut heading: Option<(usize, String)> = None;
    for (event, range) in Parser::new_ext(ja, options()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                ..
            }) => heading = Some((range.start, String::new())),
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, heading)) = &mut heading {
                    heading.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((start, text)) = heading.take()
                    && text.trim() == EVIDENCE
                {
                    return Some(start);
                }
            }
            _ => {}
        }
    }
    None
}

/// The mark of a Japanese page, which changes when the translated part of the page does: FNV-1a (64 bits) of the
/// UTF-8 bytes of [`body`]. It finds changes, not forgeries, so a hash without a dependency is enough.
pub fn mark(ja: &str) -> String {
    let hash = body(ja)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |hash: u64, b| {
            (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}

/// The first line of an English page made from a Japanese page with this mark.
fn mark_line(mark: &str) -> String {
    format!("<!-- ja: {mark} -->")
}

// ---------------------------------------------------------------------------------------------------------
// The names of the screen

/// The English texts of each Japanese text of the screen. There are several where one Japanese text is used in
/// several places.
pub struct ScreenNames(HashMap<String, Vec<String>>);

impl ScreenNames {
    /// Reads every file of `locales/ja/` and the one with the same name in `locales/en/`.
    pub fn read(locales: &Path) -> Result<Self, String> {
        let read = |path: &Path| {
            std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let ja_dir = locales.join("ja");
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&ja_dir).map_err(|e| format!("{}: {e}", ja_dir.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_some_and(|e| e == "ftl") {
                files.push(path);
            }
        }
        files.sort();
        let mut names = Self(HashMap::new());
        for ja in files {
            let en = locales.join("en").join(ja.file_name().unwrap_or_default());
            names.add(&read(&ja)?, &read(&en)?);
        }
        Ok(names)
    }

    /// Adds the texts of a Japanese file and of the English file with the same keys. Texts of several lines are
    /// left out: a page does not quote them as a name.
    fn add(&mut self, ja: &str, en: &str) {
        let en: HashMap<String, String> = messages(en).into_iter().collect();
        for (key, text) in messages(ja) {
            let name = plain_label(&with_literals(&text));
            if text.contains('\n') || name.is_empty() {
                continue;
            }
            if let Some(english) = en.get(&key) {
                let english = plain_label(&with_literals(english));
                let all = self.0.entry(name).or_default();
                if !all.contains(&english) {
                    all.push(english);
                }
            }
        }
    }
}

/// The messages of a Fluent file, `(key, text)`: the lines of a text joined with `\n`, braces as they are written.
fn messages(file: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    // Whether a further line still belongs to the last message.
    let mut open = false;
    for line in unix_lines(file).lines() {
        if let Some(more) = line.strip_prefix("    ") {
            if let (true, Some((_, text))) = (open, out.last_mut()) {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(more.trim());
            }
        } else if let Some((key, text)) = line.split_once(" =")
            && key.starts_with(|c: char| c.is_ascii_lowercase())
            && key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            out.push((key.into(), text.strip_prefix(' ').unwrap_or(text).into()));
            open = true;
        } else if !line.starts_with(' ') {
            open = false;
        }
    }
    out
}

/// The text with the string literals of Fluent in it (`{"  "}`, `{"{"}`) as the screen shows them. Anything else in
/// braces, for example a variable, stays as it is written, so that no page can quote the text as a name.
fn with_literals(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        if let Some((value, after)) = literal(rest) {
            out.push_str(&value);
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out + rest
}

/// The value of the string literal in braces at the start of `text`, and what follows it.
fn literal(text: &str) -> Option<(String, &str)> {
    let mut rest = text.strip_prefix('{')?.trim_start().strip_prefix('"')?;
    let mut value = String::new();
    loop {
        let mut chars = rest.chars();
        let c = chars.next()?;
        rest = chars.as_str();
        match c {
            '"' => return Some((value, rest.trim_start().strip_prefix('}')?)),
            '\\' => {
                let kind = chars.next()?;
                rest = chars.as_str();
                let digits = match kind {
                    'u' => 4,
                    'U' => 6,
                    '"' | '\\' => {
                        value.push(kind);
                        continue;
                    }
                    _ => return None,
                };
                let code = u32::from_str_radix(rest.get(..digits)?, 16).ok()?;
                value.push(char::from_u32(code)?);
                rest = &rest[digits..];
            }
            _ => value.push(c),
        }
    }
}

/// A text of the screen, or one that a page quotes, without its access key (`(&F)`, `(F)` at the end, or the `&` in
/// `&File`; `&&` is `&`) and without the colon or the ellipsis at its end.
fn plain_label(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = after_access_key(rest) {
            rest = after;
        } else if let Some(after) = rest.strip_prefix("&&") {
            plain.push('&');
            rest = after;
        } else {
            if c != '&' {
                plain.push(c);
            }
            rest = &rest[c.len_utf8()..];
        }
    }
    let plain = plain.trim();
    let before_dots = ["...", "…"].iter().find_map(|end| plain.strip_suffix(end));
    let plain = without_shown_key(before_dots.unwrap_or(plain)).unwrap_or(plain);
    ["...", "…", ":", "："]
        .iter()
        .find_map(|end| plain.strip_suffix(end))
        .unwrap_or(plain)
        .trim()
        .into()
}

/// What stands before an access key as the screen shows it (`保存しない(N)`), when the text ends with one.
fn without_shown_key(text: &str) -> Option<&str> {
    let (name, key) = text.strip_suffix(')')?.rsplit_once('(')?;
    let is_key =
        key.len() == 1 && key.contains(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit());
    (is_key && !name.is_empty()).then_some(name)
}

/// What follows an access key in parentheses, with the white space before it, at the start of `text`.
fn after_access_key(text: &str) -> Option<&str> {
    let inside = text.trim_start().strip_prefix(['(', '（'])?;
    let mut chars = inside.strip_prefix('&')?.chars();
    chars.next()?;
    chars.as_str().strip_prefix([')', '）'])
}

/// Whether a text has Japanese letters, or full-width letters and marks. Other characters outside of ASCII, for
/// example the arrow in `Ctrl+↑`, are the same in both languages.
fn has_japanese(text: &str) -> bool {
    text.contains(|c| {
        matches!(c, '\u{3000}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}')
    })
}

/// A text for [`has_name`]: in lower case, without quotation marks and the marks of Markdown, which are written
/// around names and in some of them, and with one space where there are several (some names have columns).
fn folded(text: &str) -> String {
    text.replace(['*', '`', '"', '“', '”', '\\'], "")
        .to_lowercase()
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a name of the screen is in a text, both [`folded`]: as whole words, of which the last may be a plural.
fn has_name(text: &str, name: &str) -> bool {
    // `_` too: the function `F_FILECLOSE_OPEN` is not the name Open.
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let after = &text[at + name.len()..];
        let starts = !name.starts_with(char::is_alphanumeric) || !text[..at].ends_with(is_word);
        let ends = !name.ends_with(char::is_alphanumeric)
            || ["", "s", "es"].iter().any(|plural| {
                after
                    .strip_prefix(plural)
                    .is_some_and(|rest| !rest.starts_with(is_word))
            });
        starts && ends
    })
}

/// The texts in 「」 on one line, of 80 characters at most.
fn quoted(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for (open, bracket) in text.match_indices('「') {
        let inside = &text[open + bracket.len()..];
        if let Some(end) = inside.find(['「', '」', '\n'])
            && inside[end..].starts_with('」')
            && (1..=80).contains(&inside[..end].chars().count())
            && !out.contains(&&inside[..end])
        {
            out.push(&inside[..end]);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------
// The parts of a page

/// What the two pages of a pair must share.
#[derive(Default)]
struct Parts {
    /// The depth of each heading.
    headings: Vec<HeadingLevel>,
    table_rows: usize,
    list_items: usize,
    /// The code blocks: their line, and their text after the word that follows the fence.
    blocks: Vec<(u32, String)>,
    /// The headings, list items, tables and code blocks in the order of the page: the line and what it is. A heading
    /// is there with the id that it gives itself (`{#id}`), except a Japanese one: that is the words of the heading.
    order: Vec<(u32, String)>,
    /// The inline code.
    code: Vec<String>,
    /// The comments, without their marks.
    comments: Vec<String>,
    /// What the reader sees: the text of the page and its code, without comments and the targets of links.
    visible: String,
    /// The same without code blocks.
    prose: String,
    /// The same without inline code.
    words: String,
}

impl Parts {
    fn say(&mut self, text: &str) {
        self.visible.push_str(text);
        self.prose.push_str(text);
        self.words.push_str(text);
    }
}

/// Reads a page as mdBook does.
fn parts(source: &str) -> Parts {
    let lines = Lines::new(source);
    let mut parts = Parts::default();
    let mut in_block = false;
    // The address in `<https://...>` is the target of the link too, not words of the page.
    let mut in_address = false;
    // The lists around the place: whether each has numbers.
    let mut lists: Vec<bool> = Vec::new();
    for (event, range) in Parser::new_ext(source, options()).into_offset_iter() {
        let line = lines.of(range.start);
        match event {
            Event::Start(Tag::Heading { level, id, .. }) => {
                parts.headings.push(level);
                let what = match id.filter(|id| id.is_ascii()) {
                    Some(id) => format!("a heading {level} {{#{id}}}"),
                    None => format!("a heading {level}"),
                };
                parts.order.push((line, what));
            }
            Event::Start(Tag::Table(columns)) => {
                let what = format!("a table with {} columns", columns.len());
                parts.order.push((line, what));
            }
            Event::Start(Tag::TableHead | Tag::TableRow) => {
                parts.table_rows += 1;
                parts.order.push((line, "a row of a table".into()));
            }
            Event::Start(Tag::List(first)) => lists.push(first.is_some()),
            Event::Start(Tag::Item) => {
                parts.list_items += 1;
                let kind = if lists.last() == Some(&true) {
                    "a numbered item"
                } else {
                    "a list item"
                };
                let what = format!("{kind} at depth {}", lists.len());
                parts.order.push((line, what));
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                parts.blocks.push((line, format!("{info}\n")));
                parts.order.push((line, "a code block".into()));
                in_block = true;
            }
            Event::Start(Tag::Link {
                link_type: LinkType::Autolink | LinkType::Email,
                ..
            }) => in_address = true,
            Event::End(TagEnd::Link) => in_address = false,
            Event::End(
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Image,
            ) => {}
            Event::End(end) => {
                in_block &= end != TagEnd::CodeBlock;
                if matches!(end, TagEnd::List(_)) {
                    lists.pop();
                }
                parts.say("\n");
            }
            Event::Text(text) => {
                if let (true, Some((_, block))) = (in_block, parts.blocks.last_mut()) {
                    block.push_str(&text);
                    parts.visible.push_str(&text);
                } else if !in_address {
                    parts.say(&text);
                }
            }
            // The reader sees a space, but the line of an include ends here ([`without_includes`]).
            Event::SoftBreak | Event::HardBreak => {
                let line = parts.prose.lines().next_back().unwrap_or("");
                parts.say(if is_include(line) { "\n" } else { " " });
            }
            Event::Code(text) => {
                parts.visible.push_str(&text);
                parts.prose.push_str(&text);
                parts.words.push(' ');
                parts.code.push(text.to_string());
            }
            // Raw HTML can hold text; the comments in it are kept apart.
            Event::Start(Tag::HtmlBlock) => {
                let html = &source[range];
                let text: String = strip_html(html).into_iter().map(|(c, _)| c).collect();
                parts.say(&text);
                parts.comments.extend(comments(html));
            }
            Event::InlineHtml(html) => parts.comments.extend(comments(&html)),
            _ => {}
        }
    }
    parts.visible = without_includes(&parts.visible);
    parts.prose = without_includes(&parts.prose);
    parts
}

/// The comments in a piece of raw HTML, without their marks.
fn comments(html: &str) -> impl Iterator<Item = String> + '_ {
    html.split("<!--")
        .skip(1)
        .filter_map(|rest| Some(rest.split_once("-->")?.0.trim().into()))
}

fn is_include(line: &str) -> bool {
    line.trim_start().starts_with("{{#")
}

/// The text without the lines that mdBook replaces by a file (`{{#include ...}}`): the reader does not see the path.
fn without_includes(text: &str) -> String {
    text.lines()
        .filter(|line| !is_include(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The files that the links of a page go to, sorted. Of an anchor only the `#` is kept, because it is made from the
/// words of a heading. A `#` without an anchor goes to the start of the page, as no `#` does.
fn link_files(source: &str) -> Vec<String> {
    let mut files: Vec<String> = help_links::links(source)
        .into_iter()
        .map(|(_, target)| match target.split_once('#') {
            Some((file, "")) => file.into(),
            Some((file, _)) => format!("{file}#"),
            None => target,
        })
        .collect();
    files.sort();
    files
}

/// The items of `list` that `other` does not have, or has fewer times.
fn missing_from<'a>(list: &'a [String], other: &[String]) -> Vec<&'a str> {
    let mut left: Vec<&String> = other.iter().collect();
    list.iter()
        .filter(|item| {
            let found = left.iter().position(|o| o == item);
            if let Some(at) = found {
                left.swap_remove(at);
            }
            found.is_none()
        })
        .map(String::as_str)
        .collect()
}

/// The words that the page says are no names of the screen, though the screen has a text with the same letters:
/// the comment `<!-- not a name: 数, 前へ -->`.
fn not_names(comments: &[String]) -> HashSet<&str> {
    comments
        .iter()
        .filter_map(|comment| comment.strip_prefix("not a name:"))
        .flat_map(|list| list.split(','))
        .map(str::trim)
        .collect()
}

/// The runs of Japanese letters in a text, each once.
fn japanese(text: &str) -> Vec<&str> {
    let mut runs: Vec<&str> = text
        .split(|c: char| !matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}'))
        .filter(|run| !run.is_empty())
        .collect();
    runs.sort_unstable();
    runs.dedup();
    runs
}

// ---------------------------------------------------------------------------------------------------------
// Comparing

/// Compares an English page with the Japanese one.
fn check_page(ja: &Page, en: &Page, names: &ScreenNames, found: &mut Found) {
    let mut say = |what: String| {
        found
            .problems
            .push(format!("docs/help/en/{}: {what}", en.path));
    };
    let source = unix_lines(&en.source);
    let ja_body = body(&ja.source);

    let expected = mark_line(&mark(&ja.source));
    let first = source.lines().next().unwrap_or("");
    if first != expected {
        let is_mark = first
            .strip_prefix("<!-- ja: ")
            .and_then(|rest| rest.strip_suffix(" -->"))
            .is_some_and(|m| m.len() == 16 && m.bytes().all(|b| b.is_ascii_hexdigit()));
        say(if is_mark {
            format!(
                "docs/help/ja/{} has changed since this page was made from it. Make the same change here, then write `{expected}` as the first line",
                ja.path
            )
        } else {
            format!("the first line must be the mark of the Japanese page: `{expected}`")
        });
    }

    let (pj, pe) = (parts(&ja_body), parts(&source));
    if pj.headings != pe.headings {
        let depths = |levels: &[HeadingLevel]| {
            let all: Vec<String> = levels.iter().map(ToString::to_string).collect();
            all.join(" ")
        };
        say(format!(
            "the headings differ in number or depth: {} in Japanese, {} in English",
            depths(&pj.headings),
            depths(&pe.headings)
        ));
    }
    for (what, in_ja, in_en) in [
        ("rows of tables", pj.table_rows, pe.table_rows),
        ("list items", pj.list_items, pe.list_items),
        ("code blocks", pj.blocks.len(), pe.blocks.len()),
    ] {
        if in_ja != in_en {
            say(format!("{what}: {in_ja} in Japanese, {in_en} in English"));
        }
    }
    // The order is worth a line only when the numbers are the same: else the first difference follows from them.
    if pj.headings.len() == pe.headings.len()
        && pj.table_rows == pe.table_rows
        && pj.list_items == pe.list_items
        && pj.blocks.len() == pe.blocks.len()
        && let Some(((_, in_ja), (line, in_en))) =
            pj.order.iter().zip(&pe.order).find(|(j, e)| j.1 != e.1)
        && pj.headings == pe.headings
    {
        say(format!(
            "the order, the depth or an id differs from line {line}: {in_en}, in Japanese it is {in_ja}"
        ));
    }
    for ((_, in_ja), (line, in_en)) in pj.blocks.iter().zip(&pe.blocks) {
        // The lines with Japanese in them may be translated, each into one line.
        let same = in_ja.lines().count() == in_en.lines().count()
            && in_ja
                .lines()
                .zip(in_en.lines())
                .all(|(ja, en)| ja == en || has_japanese(ja));
        if !same {
            say(format!(
                "the code block at line {line} is not the one of the Japanese page"
            ));
        }
    }
    let (lj, le) = (link_files(&ja_body), link_files(&source));
    if lj != le {
        say(format!(
            "the links go to other files: only in Japanese {:?}, only in English {:?}",
            missing_from(&lj, &le),
            missing_from(&le, &lj)
        ));
    }

    let code: HashSet<&str> = pe.code.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    for word in &pj.code {
        if has_japanese(word) || code.contains(word.as_str()) || !seen.insert(word) {
            continue;
        }
        let keys: Vec<&str> = word
            .split('+')
            .map(|key| {
                KEYS.iter()
                    .find(|(ja, _)| *ja == key)
                    .map_or(key, |(_, en)| en)
            })
            .collect();
        if !code.contains(keys.join("+").as_str()) {
            say(format!("the code word `{word}` is missing"));
        }
    }

    if source.contains("根拠") {
        say("the section 根拠 of the Japanese page is not translated: leave it out".into());
    }

    let text = folded(&pe.visible);
    let not_names = not_names(&pe.comments);
    let mut seen = HashSet::new();
    for quote in quoted(&pj.prose) {
        let name = plain_label(quote);
        let Some(english) = names.0.get(&name) else {
            continue;
        };
        if not_names.contains(name.as_str())
            || english.iter().any(|e| has_name(&text, &folded(e)))
            || !seen.insert(name.clone())
        {
            continue;
        }
        say(format!(
            "the name on the English screen for 「{name}」 is missing: {}. If it is no name of the screen here, add the line `<!-- not a name: {name} -->`",
            english.join(" / ")
        ));
    }

    let left = japanese(&pe.words);
    if !left.is_empty() {
        found.notes.push(format!(
            "docs/help/en/{}: Japanese letters in the text (right only for sample characters): {}",
            en.path,
            left.join(" ")
        ));
    }
}

/// Compares every English page with the Japanese page of the same name.
pub fn check_pages(ja: &[Page], en: &[Page], names: &ScreenNames) -> Found {
    let japanese: HashMap<&str, &Page> = ja.iter().map(|p| (p.path.as_str(), p)).collect();
    let mut found = Found::default();
    for page in en.iter().filter(|p| p.path != SUMMARY) {
        match japanese.get(page.path.as_str()) {
            Some(source) => check_page(source, page, names, &mut found),
            None => found.problems.push(format!(
                "docs/help/en/{0}: there is no Japanese page docs/help/ja/{0}. Rename or delete this page as the Japanese one was",
                page.path
            )),
        }
    }
    found
}

/// A chapter of a table of contents.
struct Chapter {
    /// How deep the list is that it is in; 0 outside of a list.
    depth: usize,
    file: String,
    title: String,
}

/// The chapters of a `SUMMARY.md`, in order.
fn chapters(summary: &str) -> Vec<Chapter> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut chapter: Option<Chapter> = None;
    for event in Parser::new_ext(summary, options()) {
        match event {
            Event::Start(Tag::List(_)) => depth += 1,
            Event::End(TagEnd::List(_)) => depth -= 1,
            Event::Start(Tag::Link { dest_url, .. }) => {
                chapter = Some(Chapter {
                    depth,
                    file: dest_url.to_string(),
                    title: String::new(),
                });
            }
            Event::End(TagEnd::Link) => out.extend(chapter.take()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(chapter) = &mut chapter {
                    chapter.title.push_str(&text);
                }
            }
            _ => {}
        }
    }
    out
}

/// The text of the first `# ` heading of a page.
fn title(page: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for event in Parser::new_ext(page, options()) {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) => inside = true,
            Event::End(TagEnd::Heading(_)) if inside => break,
            Event::Text(text) | Event::Code(text) if inside => out.push_str(&text),
            _ => {}
        }
    }
    out
}

/// Compares the two books: every page is in both, the tables of contents have the same chapters in the same order and
/// depth, and a title that is the same in the Japanese table and on the Japanese page is so in English. Nothing is
/// checked until there is an English `SUMMARY.md`: before, there is no English book.
pub fn check_book(ja: &[Page], en: &[Page]) -> Vec<String> {
    fn pages(book: &[Page]) -> HashMap<&str, &str> {
        book.iter()
            .map(|p| (p.path.as_str(), p.source.as_str()))
            .collect()
    }
    let (ja_pages, en_pages) = (pages(ja), pages(en));
    let Some(en_summary) = en_pages.get(SUMMARY) else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    for page in ja {
        if !en_pages.contains_key(page.path.as_str()) {
            problems.push(format!(
                "docs/help/en/{0}: missing. Translate docs/help/ja/{0} (docs/help/README.md)",
                page.path
            ));
        }
    }

    let ja_chapters = chapters(ja_pages.get(SUMMARY).copied().unwrap_or(""));
    let en_chapters = chapters(en_summary);
    // One chapter too many moves all that follow, so only the first difference is told.
    let place = |chapter: Option<&Chapter>| {
        chapter.map_or("nothing more".into(), |c| {
            format!("`{}` at depth {}", c.file, c.depth)
        })
    };
    for at in 0..ja_chapters.len().max(en_chapters.len()) {
        let (j, e) = (ja_chapters.get(at), en_chapters.get(at));
        if j.map(|c| (c.depth, &c.file)) != e.map(|c| (c.depth, &c.file)) {
            problems.push(format!(
                "docs/help/en/{SUMMARY}: chapter {} is {}, in the Japanese one it is {}",
                at + 1,
                place(e),
                place(j)
            ));
            break;
        }
    }

    let ja_titles: HashMap<&str, &str> = ja_chapters
        .iter()
        .map(|c| (c.file.as_str(), c.title.as_str()))
        .collect();
    for chapter in &en_chapters {
        let file = chapter.file.as_str();
        let (Some(ja_title), Some(ja_page), Some(en_page)) =
            (ja_titles.get(file), ja_pages.get(file), en_pages.get(file))
        else {
            continue;
        };
        let on_page = title(en_page);
        if *ja_title == title(ja_page) && chapter.title != on_page {
            problems.push(format!(
                "docs/help/en/{file}: the title is \"{on_page}\", but \"{}\" in {SUMMARY}",
                chapter.title
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(path: &str, source: &str) -> Page {
        Page {
            path: path.into(),
            source: source.into(),
        }
    }

    /// The names of a small screen.
    fn names() -> ScreenNames {
        let mut names = ScreenNames(HashMap::new());
        names.add(
            "# comment\nfind = 検索(&F)...\nfind-title = 検索\nsave = 保存(&S)\nnumber = 数\nno = 保存しない(N)\nall = 全部を保存\nlong =\n    一行目\n    二行目\n",
            "# comment\nfind = &Find...\nfind-title = Search\nsave = &Save\nnumber = Count\nno = Don't save(N)\nall = Save  All\nlong =\n    One\n    Two\n",
        );
        names
    }

    /// What the check says of an English text (without its mark) for a Japanese one.
    fn compare(ja: &str, en: &str) -> Found {
        let en = format!("{}\n{en}", mark_line(&mark(ja)));
        check_pages(&[page("a.md", ja)], &[page("a.md", &en)], &names())
    }

    #[track_caller]
    fn assert_fine(ja: &str, en: &str) {
        let found = compare(ja, en);
        assert!(found.problems.is_empty(), "{:?}", found.problems);
    }

    #[track_caller]
    fn assert_problem(ja: &str, en: &str, part: &str) {
        let found = compare(ja, en).problems;
        assert!(found.len() == 1 && found[0].contains(part), "{found:?}");
    }

    #[test]
    fn the_mark_is_the_one_the_translators_used() {
        // What `digest` of the first check, a Python script, gave for these texts.
        let page = "# 題\n\n「検索」の `Ctrl+F`。\n\n## 根拠\n\n- 試験\n";
        assert_eq!(mark(page), "3f86bf64edf34d47");
        assert_eq!(mark("# A"), "d978317c9108276d");
        assert_eq!(mark(""), "af63c74c8601c8dd");
    }

    #[test]
    fn the_mark_ignores_the_evidence_and_the_line_ends() {
        let page = "# 題\n\n文。\n";
        assert_eq!(mark(page), mark("# 題\r\n\r\n文。\r\n"));
        assert_eq!(mark(page), mark("# 題\n\n文。\n\n## 根拠\n\n- 試験\n"));
        assert_eq!(mark(page), mark("# 題\n\n文。  \n\n\n"));
        assert_ne!(mark(page), mark("# 題\n\n別の文。\n"));
    }

    #[test]
    fn only_the_heading_of_the_evidence_ends_the_page() {
        for (end, rest) in [
            ("## 根拠の確認方法\n", "## How to check\n"),
            ("```\n## 根拠\n```\n", "```\n## 根拠\n```\n"),
            ("### 根拠\n", "### Evidence\n"),
        ] {
            let page = |more: &str| format!("# 題\n\n{end}\n{more}");
            assert_ne!(mark(&page("")), mark(&page("`x`\n")), "{end}");
            let found = compare(&page("`x`\n"), &format!("# Title\n\n{rest}")).problems;
            assert!(
                found.iter().any(|p| p.contains("`x` is missing")),
                "{found:?}"
            );
        }
        assert_eq!(mark("# 題\n"), mark("# 題\n\n## 根拠 {#why}\n\n`x`\n"));
    }

    #[test]
    fn a_good_page_has_no_problems() {
        assert_fine(
            "# 題 {#top}\n\n- 「検索」の `Ctrl+BkSp`\n\n| a | b |\n|---|---|\n| [次](b.md#動き) | c |\n\n```sh\nls\n```\n\n## 根拠\n\n- [x](y.md) `z`\n",
            "# Title {#top}\n\n- `Ctrl+Backspace` of **Find**\n\n| a | b |\n|---|---|\n| [Next](b.md#behavior) | c |\n\n```sh\nls\n```\n",
        );
    }

    #[test]
    fn a_page_of_a_windows_checkout_has_no_problems() {
        let ja = "# 題\n\n文。\n";
        let en = format!("{}\n# Title\n\nText.\n", mark_line(&mark(ja)));
        let crlf = |text: &str| page("a.md", &text.replace('\n', "\r\n"));
        let found = check_pages(&[crlf(ja)], &[crlf(&en)], &names());
        assert!(found.problems.is_empty(), "{:?}", found.problems);
    }

    #[test]
    fn a_missing_or_old_mark_is_caught_with_the_line_to_write() {
        let ja = page("a.md", "# 題\n");
        let line = mark_line(&mark(&ja.source));
        for (en, part) in [
            ("# Title\n", "the first line must be"),
            ("<!-- ja: 0123456789abcdef -->\n# Title\n", "has changed"),
        ] {
            let found = check_pages(&[page("a.md", "# 題\n")], &[page("a.md", en)], &names());
            assert_eq!(found.problems.len(), 1, "{:?}", found.problems);
            assert!(found.problems[0].contains(part), "{}", found.problems[0]);
            assert!(found.problems[0].contains(&line), "{}", found.problems[0]);
        }
    }

    #[test]
    fn a_different_structure_is_caught() {
        assert_problem("# 題\n\n## 例\n", "# Title\n\n### Example\n", "headings");
        assert_problem("- あ\n- い\n", "- a\n", "list items: 2 in Japanese, 1");
        assert_problem(
            "| あ |\n|---|\n| い |\n",
            "| a |\n|---|\n",
            "rows of tables: 2 in Japanese, 1",
        );
        assert_problem("```\nls\n```\n", "Text\n", "code blocks: 1 in Japanese, 0");
        assert_problem("## 例 {#a}\n", "## Example {#b}\n", "a heading h2 {#b}, in");
        assert_problem(
            "## あ {#a}\n\n## い\n",
            "## A\n\n## B {#a}\n",
            "from line 2: a heading h2, in Japanese it is a heading h2 {#a}",
        );
        assert_fine("## 例 {#例}\n", "## Example\n");
        assert_fine("## 逆向き {#逆向き}\n", "## Reverse\n");
        assert_problem("[あ](b.md)\n", "[a](c.md)\n", "only in Japanese [\"b.md\"]");
    }

    #[test]
    fn another_order_depth_or_kind_is_caught() {
        for (ja, en) in [
            ("- あ\n  - い\n", "- a\n- b\n"),
            ("- あ\n\n## 例\n", "## Example\n\n- a\n"),
            ("1. あ\n", "- a\n"),
            ("| あ | い |\n|---|---|\n", "| a |\n|---|\n"),
        ] {
            assert_problem(ja, en, "the order, the depth or an id differs from line");
        }
    }

    #[test]
    fn a_lost_anchor_is_caught() {
        assert_problem(
            "[あ](b.md#い)\n",
            "[a](b.md)\n",
            "only in Japanese [\"b.md#\"]",
        );
        assert_problem(
            "[あ](b.md#い)\n",
            "[a](b.md#)\n",
            "only in Japanese [\"b.md#\"]",
        );
    }

    #[test]
    fn a_link_that_is_there_only_once_is_caught() {
        assert_problem(
            "[あ](b.md) [い](b.md)\n",
            "[a](b.md)\n",
            "only in Japanese [\"b.md\"], only in English []",
        );
    }

    #[test]
    fn a_changed_code_block_is_caught_unless_it_holds_japanese() {
        assert_problem(
            "文。\n\n```\nls -a\n```\n",
            "Text.\n\n```\nls -l\n```\n",
            "the code block at line 4",
        );
        assert_problem("```\na → b\n```\n", "```\na → c\n```\n", "the code block");
        assert_problem(
            "```\n# 一覧\nls\n```\n",
            "```\n# List\nps\n```\n",
            "the code block",
        );
        for changed in ["ps\nls", "ls\nps\nps", "ls\n  ps", "ls"] {
            assert_problem(
                "```\n# 一覧\nls\nps\n```\n",
                &format!("```\n# List\n{changed}\n```\n"),
                "the code block",
            );
        }
        assert_fine("```\n# 一覧\nls\n```\n", "```\n# List\nls\n```\n");
    }

    #[test]
    fn a_lost_code_word_is_caught() {
        assert_problem(
            "`F_COPY` と `Ctrl+C`\n",
            "`Ctrl+C`\n",
            "`F_COPY` is missing",
        );
        assert_problem("`Ctrl+BkSp`\n", "`Ctrl+Del`\n", "`Ctrl+BkSp` is missing");
        assert_problem("`Ctrl+Shift+↑`\n", "`Ctrl+Shift`\n", "`Ctrl+Shift+↑`");
        assert_fine("`End(Help)` と `例`\n", "`End` and `example`\n");
    }

    #[test]
    fn a_wrong_name_of_the_screen_is_caught() {
        assert_problem("「保存」を押す\n", "Press **Store**\n", "missing: Save.");
        assert_problem("「保存(S)」を押す\n", "Press **Store**\n", "「保存」");
        assert_fine("「保存」を押す\n", "Press **Save**\n");
        // An access key that the text of the screen has without `&`.
        for quote in ["「保存しない」\n", "「保存しない(N)」\n"] {
            assert_problem(quote, "**No**\n", "missing: Don't save.");
            assert_fine(quote, "**Don't save**\n");
        }
        // Either name of a text that the screen has twice.
        assert_fine("「検索」\n", "**Find**\n");
        assert_fine("「検索」\n", "**Search**\n");
        assert_problem("「検索」\n", "**Look**\n", "Find / Search");
        // The marks of Markdown in the quotation do not hide the name.
        assert_problem("「**保存**」\n", "**Store**\n", "Save");
        assert_problem("「[保存](a.md)」\n", "[Store](a.md)\n", "Save");
        // Not a text of the screen, or not a quote of the page.
        assert_fine("「言葉」\n", "A word\n");
        assert_fine("<!-- 「保存」 -->\n文\n", "Text\n");
    }

    #[test]
    fn a_name_counts_only_where_the_reader_sees_it() {
        assert_problem("[「検索」](search.md)\n", "[Look](search.md)\n", "Search");
        assert_problem("「保存」\n", "Store <!-- Save -->\n", "Save");
        assert_problem("「保存」\n", "<!-- Save -->\n\nStore\n", "Save");
        assert_problem(
            "「保存」 <https://x.y/save>\n",
            "<https://x.y/save>\n",
            "Save",
        );
        assert_problem(
            "```\n{{#include save.lua}}\n```\n\n「保存」\n",
            "```\n{{#include save.lua}}\n```\n\nIt\n",
            "Save",
        );
        assert_fine("[「検索」](a.md)\n", "[Search](a.md)\n");
        assert_fine("`あ` 「保存」\n", "`Save`\n");
        assert_fine("```\nあ\n```\n\n「保存」\n", "```\nSave\n```\n\nIt\n");
    }

    #[test]
    fn a_name_is_whole_words() {
        assert_problem("「検索」\n", "**research** and findings\n", "Search");
        assert_problem("「検索」\n", "`F_SEARCH_NEXT` `F_FIND`\n", "Search");
        assert_fine("「検索」\n", "Several SEARCHES\n");
        assert_fine("「保存」\n", "Two saves.\n");
        assert_fine("「全部を保存」\n", "**Save\nAll**\n");
        assert_problem("- 「全部を保存」\n- あ\n", "- Save\n- All\n", "Save  All");
    }

    #[test]
    fn a_word_that_is_no_name_can_be_left_out() {
        assert_problem("「数」\n", "A number\n", "<!-- not a name: 数 -->");
        assert_fine("「数」\n", "<!-- not a name: 前へ, 数 -->\n\nA number\n");
        assert_problem(
            "「数」\n\n```\nあ\n```\n",
            "A number\n\n```\n<!-- not a name: 数 -->\n```\n",
            "Count",
        );
    }

    #[test]
    fn the_evidence_section_is_not_translated() {
        assert_problem("文\n\n## 根拠\n", "Text (根拠)\n", "leave it out");
    }

    #[test]
    fn japanese_letters_outside_of_code_are_a_note() {
        let found = compare("文 `あ`\n", "Text かな `あ`\n\n```\nい\n```\n");
        assert_eq!(found.notes.len(), 1);
        assert!(found.notes[0].ends_with(": かな"), "{}", found.notes[0]);
        assert!(compare("文 `あ`\n", "Text `あ`\n").notes.is_empty());
    }

    #[test]
    fn a_page_without_a_japanese_one_is_caught() {
        let found = check_pages(&[], &[page("a.md", "# A\n")], &names());
        assert!(found.problems[0].contains("there is no Japanese page"));
    }

    #[test]
    fn labels_are_reduced_to_names() {
        assert_eq!(plain_label("検索(&F)..."), "検索");
        assert_eq!(plain_label("名前 （&N）："), "名前");
        assert_eq!(plain_label("Save && &Close"), "Save & Close");
        assert_eq!(plain_label("関数()"), "関数()");
        assert_eq!(plain_label("保存しない(N)"), "保存しない");
        assert_eq!(plain_label("Open (O)..."), "Open");
        assert_eq!(plain_label("段(X1)"), "段(X1)");
        assert_eq!(plain_label("(N)"), "(N)");
    }

    #[test]
    fn a_name_with_a_literal_in_its_text_is_looked_up() {
        // `grep-result-target` in `search.ftl`
        let mut names = ScreenNames(HashMap::new());
        names.add(
            "target = 検索対象{\"       \"}\nrule = { $rule } 対象\n",
            "target = Search Target{\"        \"}\nrule = { $rule } target\n",
        );
        assert_eq!(names.0["検索対象"], ["Search Target"]);
        assert!(!names.0.contains_key("対象"));
    }

    #[test]
    fn the_literals_of_fluent_are_resolved() {
        assert_eq!(with_literals(r#"a {"{"} b { "}" }"#), "a { b }");
        assert_eq!(with_literals(r#"{"\"\\\u00e9\U01F602"}!"#), "\"\\é😂!");
        // not a literal: as it is written
        for text in ["{ $count }", "{", r#"{"a"#, r#"{"\x"}"#, r#"{"\u30あ"}"#] {
            assert_eq!(with_literals(text), text);
        }
    }

    #[test]
    fn the_texts_of_a_fluent_file() {
        let file = "# a = b\none = 1\n\nshort =\n    x\ntwo =\n    a\n    b = c\n-term = t\n    not of two\n";
        let expected = [("one", "1"), ("short", "x"), ("two", "a\nb = c")];
        assert_eq!(
            messages(file),
            expected.map(|(k, t)| (k.to_string(), t.to_string()))
        );
    }

    const JA_SUMMARY: &str = "# 目次\n\n[初めに](a.md)\n\n- [章](b.md)\n  - [節](c.md)\n";

    /// The two books, the English one with this table of contents.
    fn book(en_summary: &str) -> Vec<String> {
        let ja = [
            page("SUMMARY.md", JA_SUMMARY),
            page("a.md", "# 初めに\n"),
            page("b.md", "# 章\n"),
            page("c.md", "# 別の題\n"),
        ];
        let en = [
            page("SUMMARY.md", en_summary),
            page("a.md", "<!-- ja: x -->\n# Start\n"),
            page("b.md", "# Chapter\n"),
            page("c.md", "# Another title\n"),
        ];
        check_book(&ja, &en)
    }

    #[test]
    fn books_with_the_same_chapters_have_no_problems() {
        let found = book("# Contents\n\n[Start](a.md)\n\n- [Chapter](b.md)\n  - [Section](c.md)\n");
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn another_order_or_depth_is_caught() {
        for summary in [
            "[Start](a.md)\n\n- [Section](c.md)\n  - [Chapter](b.md)\n",
            "[Start](a.md)\n\n- [Chapter](b.md)\n- [Section](c.md)\n",
            "[Start](a.md)\n\n- [Chapter](b.md)\n",
        ] {
            let found = book(summary);
            assert!(
                found.len() == 1 && found[0].contains("in the Japanese one it is"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_title_that_differs_only_in_english_is_caught() {
        let found = book("[Start](a.md)\n\n- [Part](b.md)\n  - [Section](c.md)\n");
        assert!(
            found.len() == 1 && found[0].contains("the title is \"Chapter\", but \"Part\""),
            "{found:?}"
        );
    }

    #[test]
    fn a_missing_page_is_caught_only_when_there_is_a_table_of_contents() {
        let ja = [page("SUMMARY.md", "- [章](b.md)\n"), page("b.md", "# 章\n")];
        assert!(check_book(&ja, &[]).is_empty());
        let found = check_book(&ja, &[page("SUMMARY.md", "- [Chapter](b.md)\n")]);
        assert!(
            found.len() == 1 && found[0].contains("docs/help/en/b.md: missing"),
            "{found:?}"
        );
    }
}

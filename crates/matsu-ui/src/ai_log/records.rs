//! The records of the AI log tab (ADR-0030 decision 6), as plain data: what was sent to an AI, what came back, and
//! the text the tab shows for them.
//!
//! The records are kept in memory only. Nothing here reads or writes a file, and the types are not serializable:
//! the log is not part of the autosave of unsaved documents (ADR-0022) or of any saved state, and it is gone when
//! the tab or the app closes (ADR-0028 decision 3's way of thinking: the output of a tool is not written to disk).

use std::collections::VecDeque;
use std::time::Duration;

use chrono::{DateTime, Local};
use matsu_i18n::{Key, Language, key, tr};

use crate::ai_send::Target;

/// How many records the log keeps. The oldest ones are dropped (ADR-0030 案 6 says "about 50").
pub(crate) const MAX_RECORDS: usize = 50;

/// How many bytes of one text of a record (the command line, the input, the answer, stderr) are kept.
///
/// 256 KiB is what the preview tab shows of a document ([`crate::preview::text::MAX_BYTES`]) through the same text
/// view, so it is known to draw. The worst case is `MAX_RECORDS` records of four such texts, 50 MiB; an ordinary
/// prompt and answer are a few KiB. The log is for reading what was sent and what came back, not for storing it,
/// and the text that was really sent is in the document.
pub(crate) const MAX_TEXT_BYTES: usize = 256 << 10;

/// The name of one record, unique in a log. A record that was dropped by the limit keeps its number: it is never
/// given to another record, so a late `finish` cannot land on the wrong one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct RecordId(pub(crate) u64);

/// A text of a record, cut to [`MAX_TEXT_BYTES`] if it was longer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LogText {
    text: String,
    /// The size of the text before it was cut, when it was cut.
    cut_from: Option<usize>,
}

impl LogText {
    pub(crate) fn new(text: String) -> Self {
        Self::sized(text, None)
    }

    /// `text` is the head of a text that has `whole` bytes (`None`: `text` is all of it).
    pub(crate) fn sized(mut text: String, whole: Option<usize>) -> Self {
        let original = whole.unwrap_or(text.len()).max(text.len());
        if original <= MAX_TEXT_BYTES {
            return Self {
                text,
                cut_from: None,
            };
        }
        if text.len() > MAX_TEXT_BYTES {
            let mut end = MAX_TEXT_BYTES;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text.truncate(end);
        }
        // `truncate` keeps the allocation of the whole text; the limit is for the memory the log holds.
        text.shrink_to_fit();
        Self {
            text,
            cut_from: Some(original),
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.text
    }

    /// The size before the cut, or `None` if the text is whole.
    pub(crate) fn cut_from(&self) -> Option<usize> {
        self.cut_from
    }
}

/// What the caller knows when a run starts.
#[derive(Clone, Debug)]
pub(crate) struct Started {
    /// The name of the one-liner (the name the user gave it).
    pub(crate) name: String,
    /// The command line as it is run.
    pub(crate) command_line: String,
    /// The mode of the run (ADR-0035): `None` is mode a (the text goes as the prompt, nothing is added); `Some` is
    /// mode b, with the instruction that the user wrote. The one value says both, so they cannot disagree.
    pub(crate) instruction: Option<String>,
    /// Which text was sent.
    pub(crate) target: Target,
    /// The text sent to the command's stdin.
    pub(crate) input: String,
    /// The size of the whole input when `input` is only its head (a text that is read up to a limit); `None` when
    /// `input` is all of it.
    pub(crate) input_size: Option<usize>,
    pub(crate) started_at: DateTime<Local>,
}

/// Whether the text of a record went to the command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Sending {
    /// The command was started, however it ended: it may have read the text.
    #[default]
    Sent,
    /// The user declined, or the command was never started.
    NotSent,
}

/// What the caller knows when the run ends.
#[derive(Clone, Debug, Default)]
pub(crate) struct Finished {
    pub(crate) sending: Sending,
    /// The answer: the command's stdout.
    pub(crate) output: String,
    pub(crate) stderr: String,
    /// How much of the standard error `stderr` has: the runner keeps only the first part of a long one.
    pub(crate) stderr_kept: Kept,
    /// `None` when the command did not start, or was ended by a signal.
    pub(crate) exit_code: Option<i32>,
    pub(crate) elapsed: Duration,
}

/// One run.
#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub(crate) id: RecordId,
    pub(crate) name: String,
    pub(crate) command_line: LogText,
    /// Mode a is `None`, mode b has the instruction (see [`Started::instruction`]).
    pub(crate) instruction: Option<LogText>,
    pub(crate) target: Target,
    pub(crate) input: LogText,
    pub(crate) started_at: DateTime<Local>,
    /// `None` while the run goes on.
    pub(crate) result: Option<RecordResult>,
}

/// How much of a run its record has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kept {
    #[default]
    Whole,
    /// A text was over a limit ([`MAX_TEXT_BYTES`], or the one of the runner), and only its head is there.
    Part,
}

/// How a run ended.
#[derive(Clone, Debug)]
pub(crate) struct RecordResult {
    pub(crate) sending: Sending,
    pub(crate) output: LogText,
    pub(crate) stderr: LogText,
    pub(crate) exit_code: Option<i32>,
    pub(crate) elapsed: Duration,
}

/// The records of one window, the newest last.
#[derive(Debug, Default)]
pub(crate) struct Log {
    records: VecDeque<Record>,
    next_id: u64,
}

impl Log {
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.records.len()
    }

    #[cfg(test)]
    pub(crate) fn records(&self) -> impl Iterator<Item = &Record> {
        self.records.iter()
    }

    #[cfg(test)]
    pub(crate) fn get(&self, id: RecordId) -> Option<&Record> {
        self.records.iter().find(|record| record.id == id)
    }

    /// Adds a running record at the end; the oldest is dropped when there are more than [`MAX_RECORDS`].
    pub(crate) fn begin(&mut self, started: Started) -> RecordId {
        let id = RecordId(self.next_id);
        self.next_id += 1;
        self.records.push_back(Record {
            id,
            name: started.name,
            command_line: LogText::new(started.command_line),
            instruction: started.instruction.map(LogText::new),
            target: started.target,
            input: LogText::sized(started.input, started.input_size),
            started_at: started.started_at,
            result: None,
        });
        while self.records.len() > MAX_RECORDS {
            self.records.pop_front();
        }
        id
    }

    /// Ends record `id`. Returns how much of the run the record has, or `None` when the record is not there (dropped by
    /// the limit) or has ended.
    pub(crate) fn finish(&mut self, id: RecordId, finished: Finished) -> Option<Kept> {
        let record = self
            .records
            .iter_mut()
            .find(|record| record.id == id && record.result.is_none())?;
        let result = record.result.insert(RecordResult {
            sending: finished.sending,
            output: LogText::new(finished.output),
            stderr: LogText::new(finished.stderr),
            exit_code: finished.exit_code,
            elapsed: finished.elapsed,
        });
        let texts = [
            Some(&record.command_line),
            record.instruction.as_ref(),
            Some(&record.input),
            Some(&result.output),
            Some(&result.stderr),
        ];
        let cut = finished.stderr_kept == Kept::Part
            || texts
                .into_iter()
                .flatten()
                .any(|text| text.cut_from().is_some());
        Some(if cut { Kept::Part } else { Kept::Whole })
    }

    /// The text of the whole log, as Markdown for the text view.
    pub(crate) fn markdown(&self) -> String {
        self.markdown_in(matsu_i18n::language())
    }

    /// [`markdown`](Self::markdown) with the words of `language` (an argument for the tests). The words are the
    /// language's, the marks of Markdown are written here, and the texts of the records are left as they are.
    fn markdown_in(&self, language: Language) -> String {
        if self.records.is_empty() {
            return key!("ai-log-empty").text_for(language).to_owned();
        }
        let mut out = String::new();
        for (number, record) in self.records.iter().enumerate() {
            if number > 0 {
                out.push_str("\n---\n\n");
            }
            write_record(&mut out, record, language);
        }
        out
    }
}

fn write_record(out: &mut String, record: &Record, language: Language) {
    out.push_str(&format!(
        "## {} (#{})\n\n",
        escape_inline(&record.name),
        record.id.0 + 1
    ));
    let started = record.started_at.format("%Y-%m-%d %H:%M:%S").to_string();
    write_line(out, &tr!("ai-log-started", time = started; language));
    let state = match &record.result {
        None => {
            let running = key!("ai-log-running-word").text_for(language);
            tr!("ai-log-running", running = format!("**{running}**"); language)
        }
        Some(result) => {
            let time = format_elapsed(result.elapsed, language);
            match result.exit_code {
                Some(code) => tr!("ai-log-ended", code = code, time = time; language),
                None => tr!("ai-log-ended-without-code", time = time; language),
            }
        }
    };
    write_line(out, &state);
    let sending = record
        .result
        .as_ref()
        .map_or(Sending::Sent, |result| result.sending);
    let mode = match (sending, &record.instruction, record.target) {
        (Sending::Sent, None, Target::Selection) => key!("ai-log-mode-a"),
        (Sending::Sent, None, Target::Document) => key!("ai-log-mode-a-document"),
        (Sending::Sent, Some(_), _) => key!("ai-log-mode-b"),
        (Sending::NotSent, None, _) => key!("ai-log-mode-a-not-sent"),
        (Sending::NotSent, Some(_), _) => key!("ai-log-mode-b-not-sent"),
    };
    write_line(out, mode.text_for(language));
    let mut text = |label: Key, text: &LogText| write_text(out, label, text, language);
    text(key!("ai-log-command-line"), &record.command_line);
    if let Some(instruction) = &record.instruction {
        text(key!("ai-log-instructions"), instruction);
    }
    text(key!("ai-log-input"), &record.input);
    if let Some(result) = &record.result {
        text(key!("ai-log-answer"), &result.output);
        text(key!("ai-log-stderr"), &result.stderr);
    }
}

/// A paragraph of one line.
fn write_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push_str("\n\n");
}

fn write_text(out: &mut String, label: Key, text: &LogText, language: Language) {
    out.push_str(&format!("**{}**", label.text_for(language)));
    if text.cut_from().is_none() {
        let count = text.as_str().chars().count();
        out.push_str(&tr!("ai-log-characters", count = count; language));
    }
    out.push_str("\n\n");
    if let Some(original) = text.cut_from() {
        let kept = MAX_TEXT_BYTES / 1024;
        let note = tr!("ai-log-cut", size = kept, original = original; language);
        write_line(out, &format!("*{note}*"));
    }
    if text.as_str().is_empty() {
        write_line(out, key!("ai-log-none").text_for(language));
        return;
    }
    // Only the line endings are changed, for the text view; the record keeps the text as it was.
    let shown = text.as_str().replace("\r\n", "\n").replace('\r', "\n");
    let fence = "`".repeat(longest_backtick_run(&shown).max(2) + 1);
    out.push_str(&fence);
    out.push('\n');
    out.push_str(&shown);
    if !shown.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&fence);
    out.push_str("\n\n");
}

fn longest_backtick_run(text: &str) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        if c == '`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}

/// `text` for a line of Markdown that is not to be read as Markdown.
fn escape_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\r' | '\n' => out.push(' '),
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '~' | '&' | '!' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn format_elapsed(elapsed: Duration, language: Language) -> String {
    let seconds = elapsed.as_secs_f64();
    if seconds < 60.0 {
        tr!("ai-log-seconds", seconds = format!("{seconds:.2}"); language)
    } else {
        let whole = elapsed.as_secs();
        tr!("ai-log-minutes", minutes = whole / 60, seconds = whole % 60; language)
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone as _;

    use super::*;

    fn at() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 11, 13, 9, 5, 7).unwrap()
    }

    fn started(name: &str) -> Started {
        Started {
            name: name.to_owned(),
            command_line: "claude -p".to_owned(),
            instruction: None,
            target: Target::Selection,
            input: "こんにちは".to_owned(),
            input_size: None,
            started_at: at(),
        }
    }

    fn finished(output: &str) -> Finished {
        Finished {
            output: output.to_owned(),
            stderr: String::new(),
            exit_code: Some(0),
            elapsed: Duration::from_millis(1250),
            ..Finished::default()
        }
    }

    #[test]
    fn a_record_is_added_running_and_ended_in_place() {
        let mut log = Log::default();
        let first = log.begin(started("要約"));
        let second = log.begin(started("翻訳"));
        assert_eq!(log.len(), 2);
        assert!(log.get(first).unwrap().result.is_none());
        let running = log.markdown();
        assert!(running.contains("**実行中**"), "{running}");
        assert!(running.contains("claude -p"));
        // The answer is not there before the run ends.
        assert!(!running.contains("答え"));

        assert_eq!(log.finish(second, finished("Hello")), Some(Kept::Whole));
        let order: Vec<&str> = log.records().map(|r| r.name.as_str()).collect();
        assert_eq!(order, ["要約", "翻訳"], "the newest is last");
        let result = log.get(second).unwrap().result.as_ref().unwrap();
        assert_eq!(result.output.as_str(), "Hello");
        assert_eq!(result.exit_code, Some(0));
        let text = log.markdown();
        assert!(text.contains("終了コード 0、1.25 秒"), "{text}");
        assert!(text.contains("Hello"));
        // The first is still running.
        assert!(text.contains("**実行中**"));
        // A run ends once.
        assert_eq!(log.finish(second, finished("again")), None);
    }

    #[test]
    fn the_record_says_the_mode_and_mode_b_has_its_instruction() {
        let mut log = Log::default();
        let plain = log.begin(started("a"));
        let mut with = started("b");
        with.instruction = Some("Translate.\n\nKeep the tone.".to_owned());
        let asked = log.begin(with);
        assert!(log.get(plain).unwrap().instruction.is_none());
        assert_eq!(
            log.get(asked)
                .unwrap()
                .instruction
                .as_ref()
                .unwrap()
                .as_str(),
            "Translate.\n\nKeep the tone."
        );
        let text = log.markdown();
        assert_eq!(text.matches("モード: a").count(), 1, "{text}");
        assert_eq!(text.matches("モード: b").count(), 1, "{text}");
        assert_eq!(
            text.matches("**指示**").count(),
            1,
            "mode a has no instruction: {text}"
        );
        assert!(text.contains("Keep the tone."), "{text}");
    }

    #[test]
    fn the_record_says_which_text_was_sent() {
        let mut log = Log::default();
        log.begin(started("selected"));
        let mut whole = started("whole");
        whole.target = Target::Document;
        log.begin(whole);
        let text = log.markdown();
        assert_eq!(text.matches("選んだ文字列をそのまま送った").count(), 1);
        assert_eq!(text.matches("文書全体をそのまま送った").count(), 1);
    }

    #[test]
    fn a_record_that_was_not_sent_does_not_say_that_it_was() {
        let mut log = Log::default();
        for (target, instruction) in [
            (Target::Selection, None),
            (Target::Document, None),
            (Target::Selection, Some("Translate.".to_owned())),
        ] {
            let mut s = started("x");
            s.target = target;
            s.instruction = instruction;
            let id = log.begin(s);
            let end = Finished {
                sending: Sending::NotSent,
                ..Finished::default()
            };
            assert_eq!(log.finish(id, end), Some(Kept::Whole));
        }
        let text = log.markdown_in(Language::Japanese);
        assert!(!text.contains("送った"), "{text}");
        assert_eq!(text.matches("モード: a（送っていない）").count(), 2);
        assert_eq!(text.matches("モード: b（送っていない）").count(), 1);
        let text = log.markdown_in(Language::English);
        assert!(!text.contains("(sent"), "{text}");
        assert_eq!(text.matches("(not sent)").count(), 3, "{text}");
    }

    #[test]
    fn a_standard_error_that_the_runner_cut_is_a_part() {
        let mut log = Log::default();
        let id = log.begin(started("x"));
        let end = Finished {
            stderr_kept: Kept::Part,
            ..finished("answer")
        };
        assert_eq!(log.finish(id, end), Some(Kept::Part));
    }

    #[test]
    fn it_keeps_the_last_fifty_records() {
        let mut log = Log::default();
        let ids: Vec<RecordId> = (0..MAX_RECORDS + 3)
            .map(|n| log.begin(started(&format!("run{n}"))))
            .collect();
        assert_eq!(log.len(), MAX_RECORDS);
        assert_eq!(log.records().next().unwrap().name, "run3");
        assert_eq!(log.records().last().unwrap().name, "run52");
        // The end of a dropped run is ignored, and the numbers are not reused.
        assert_eq!(log.finish(ids[0], finished("late")), None);
        let next = log.begin(started("next"));
        assert_eq!(next, RecordId(MAX_RECORDS as u64 + 3));
        assert!(log.get(ids[0]).is_none());
    }

    #[test]
    fn a_long_text_is_cut_on_a_character_boundary_and_says_so() {
        // Three bytes per character: the limit falls inside a character.
        let text = "あ".repeat(MAX_TEXT_BYTES);
        let cut = LogText::new(text.clone());
        assert!(cut.as_str().len() <= MAX_TEXT_BYTES);
        assert!(cut.as_str().len() > MAX_TEXT_BYTES - 3);
        assert_eq!(cut.cut_from(), Some(text.len()));
        assert!(text.starts_with(cut.as_str()));
        // The memory of the cut part is given back, not only the length.
        assert!(cut.text.capacity() < text.len() / 2);
        // A text of exactly the limit is whole.
        let whole = LogText::new("a".repeat(MAX_TEXT_BYTES));
        assert_eq!(whole.cut_from(), None);

        let mut log = Log::default();
        let id = log.begin(started("長い"));
        let kept = log.finish(
            id,
            Finished {
                output: text.clone(),
                ..finished("")
            },
        );
        assert_eq!(kept, Some(Kept::Part), "a part was left out");
        let shown = log.markdown();
        assert!(shown.contains("長いので、先頭の 256 KiB だけを残しました"));
        assert!(shown.contains(&format!("元は {} バイト", text.len())));
    }

    #[test]
    fn a_head_that_was_read_up_to_a_limit_reports_the_size_of_the_whole() {
        let head = "a".repeat(MAX_TEXT_BYTES + 10);
        let cut = LogText::sized(head, Some(5_000_000));
        assert_eq!(cut.as_str().len(), MAX_TEXT_BYTES);
        assert_eq!(cut.cut_from(), Some(5_000_000));
        // a whole text that is short stays whole, whatever the size says
        let whole = LogText::sized("abc".to_owned(), None);
        assert_eq!(whole.cut_from(), None);
    }

    #[test]
    fn the_command_line_is_cut_too() {
        let mut log = Log::default();
        let mut s = started("x");
        s.command_line = "a".repeat(MAX_TEXT_BYTES + 1);
        let id = log.begin(s);
        assert_eq!(
            log.get(id).unwrap().command_line.cut_from(),
            Some(MAX_TEXT_BYTES + 1)
        );
    }

    #[test]
    fn text_with_backticks_and_markdown_stays_text() {
        let mut log = Log::default();
        let mut s = started("*強調* [x]");
        s.input = "```rust\nfn main() {}\n```\n# 見出し\r\n行".to_owned();
        let id = log.begin(s);
        log.finish(id, finished("答え"));
        let md = log.markdown();
        // The name is escaped, so it cannot turn into emphasis or a link.
        assert!(md.contains(r"## \*強調\* \[x\] (#1)"), "{md}");
        // The fence is longer than the longest run in the text.
        assert!(
            md.contains("````\n```rust\nfn main() {}\n```\n# 見出し\n行\n````\n"),
            "{md}"
        );
        // Line endings are shown as line feeds, the record keeps its own.
        assert!(log.get(id).unwrap().input.as_str().contains("\r\n"));
    }

    #[test]
    fn an_empty_text_and_a_missing_exit_code_are_said() {
        let mut log = Log::default();
        assert_eq!(log.markdown(), "まだ記録がありません。");
        let id = log.begin(started("x"));
        log.finish(
            id,
            Finished {
                output: String::new(),
                stderr: "spawn failed".to_owned(),
                exit_code: None,
                elapsed: Duration::from_secs(75),
                ..Finished::default()
            },
        );
        let md = log.markdown();
        assert!(md.contains("終了コードなし、1 分 15 秒"), "{md}");
        assert!(md.contains("（なし）"));
        assert!(md.contains("spawn failed"));
        assert!(md.contains("開始: 2026-11-13 09:05:07"));
    }

    /// A log with every kind of line: a run that goes on, one of mode b that ended, one without an exit code, and a
    /// text that was cut.
    fn log_of_every_kind() -> Log {
        let mut log = Log::default();
        log.begin(started("running"));
        let mut whole = started("whole document");
        whole.target = Target::Document;
        log.begin(whole);
        let mut with = started("b");
        with.instruction = Some("Translate.".to_owned());
        let asked = log.begin(with);
        log.finish(asked, finished("one\ntwo"));
        let failed = log.begin(started("failed"));
        log.finish(
            failed,
            Finished {
                output: "a".repeat(MAX_TEXT_BYTES + 1),
                stderr: "x".to_owned(),
                exit_code: None,
                elapsed: Duration::from_secs(75),
                ..Finished::default()
            },
        );
        for instruction in [None, Some("Translate.".to_owned())] {
            let mut declined = started("not sent");
            declined.instruction = instruction;
            let id = log.begin(declined);
            let end = Finished {
                sending: Sending::NotSent,
                ..Finished::default()
            };
            log.finish(id, end);
        }
        log
    }

    /// The marks of Markdown of each line: what is at its start, and how many `*` it has.
    fn marks(markdown: &str) -> Vec<(String, usize)> {
        markdown
            .lines()
            .map(|line| {
                let start = line.chars().take_while(|c| "#-`*".contains(*c)).collect();
                (start, line.matches('*').count())
            })
            .collect()
    }

    #[test]
    fn the_log_has_the_same_marks_in_every_language() {
        let log = log_of_every_kind();
        let japanese = log.markdown_in(Language::Japanese);
        for language in Language::ALL {
            let text = log.markdown_in(language);
            assert_eq!(marks(&text), marks(&japanese), "{language:?}");
        }
        assert!(
            log.markdown_in(Language::English)
                .contains("State: exit code 0, 1.25 s\n")
        );
    }

    #[test]
    fn no_word_of_the_log_is_read_as_markdown() {
        for language in Language::ALL {
            let empty = Log::default().markdown_in(language);
            // without the texts of the records and the marks that `write_record` writes
            let text = log_of_every_kind().markdown_in(language);
            let mut in_text = false;
            let lines = text.lines().filter(|line| {
                let fence = line.starts_with("```");
                in_text ^= fence;
                !fence && !in_text && !line.starts_with("## ") && *line != "---"
            });
            for line in lines.chain(empty.lines()) {
                let word = line.trim_matches('*').replace("**", "");
                assert_eq!(escape_inline(&word), word, "{language:?}");
                assert!(
                    !word.starts_with(|c: char| "-+=".contains(c) || c.is_ascii_digit()),
                    "{language:?}: {word}"
                );
            }
        }
    }
}

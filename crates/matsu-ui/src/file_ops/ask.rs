//! The questions and the error messages of the file flows.
//!
//! The texts follow Sakura's (`sakura_core/sakura_rc.rc`; each function names its string).

use std::path::Path;

use crate::boxes::BoxButton;
use gpui::{AsyncWindowContext, PromptLevel};
use matsu_core::encoding::Encoding;
use matsu_core::file::{FileError, Restore, UnmappableChar};
use matsu_i18n::tr;

/// The answer to a question with three buttons (Sakura's Yes / No / Cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Yes,
    No,
    Cancel,
}

/// Asks with three buttons, in the order Yes, No, Cancel. Closing the prompt is Cancel.
pub(crate) async fn ask(
    cx: &mut AsyncWindowContext,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
    buttons: [BoxButton<'_>; 3],
) -> Answer {
    match crate::boxes::prompt_async(cx, level, message, detail, &buttons).await {
        Ok(0) => Answer::Yes,
        Ok(1) => Answer::No,
        _ => Answer::Cancel,
    }
}

/// Asks with two buttons. `true` is the first one.
pub(crate) async fn confirm(
    cx: &mut AsyncWindowContext,
    message: &str,
    detail: Option<&str>,
    buttons: [BoxButton<'_>; 2],
) -> bool {
    matches!(
        crate::boxes::prompt_async(cx, PromptLevel::Warning, message, detail, &buttons).await,
        Ok(0)
    )
}

/// Tells the user something and waits for the OK.
pub(crate) async fn tell(
    cx: &mut AsyncWindowContext,
    level: PromptLevel,
    message: &str,
    detail: Option<&str>,
) {
    let _ = crate::boxes::prompt_async(cx, level, message, detail, &[BoxButton::ok()]).await;
}

/// The name of a document in a question: its path, or 無題 (`STR_NO_TITLE1`) and the number of
/// the window (`CEditDoc::OnFileClose`).
pub(crate) fn document_title(path: Option<&Path>, untitled_number: Option<u32>) -> String {
    path.map_or_else(
        || crate::file_names::untitled_name(untitled_number),
        |p| p.display().to_string(),
    )
}

/// `STR_ERR_DLGEDITDOC31`: asked before a modified document is closed.
pub(crate) fn save_before_close_message(title: &str) -> String {
    tr!("files-close-question", title = title)
}

/// `STR_CHANGE_CHARSET`: asked before a document is closed whose text is unmodified but whose
/// encoding or BOM was changed.
pub(crate) fn charset_change_message(title: &str) -> String {
    tr!("files-close-charset-question", title = title)
}

/// `STR_ERR_CEDITVIEW_CMD29`: asked before reloading a modified file.
pub(crate) fn reload_message(title: &str) -> String {
    tr!("files-reload-question", title = title)
}

/// `STR_CODECHECKER_EOL_UNIFY`: asked when the line endings are mixed.
pub(crate) fn unify_line_endings_message(name: &str) -> String {
    tr!("files-save-eol-question", name = name)
}

/// `STR_CODECHECKER_CONFORM_LOSESOME`: asked when the encoding cannot write some characters.
/// `first` is the first of them; `total` counts all.
pub(crate) fn unmappable_message(
    encoding: Encoding,
    first: Option<&UnmappableChar>,
    total: usize,
) -> (String, String) {
    let message = tr!(
        "files-save-unmappable-question",
        encoding = encoding.combo_name()
    );
    let detail = match first {
        Some(c) => tr!(
            "files-save-unmappable-first",
            line = c.pos.line + 1,
            column = c.col_utf16 + 1,
            char = c.ch.to_string(),
            code = format!("U+{:04X}", u32::from(c.ch)),
            total = total,
        ),
        None => tr!("files-save-unmappable-total", total = total),
    };
    (message, detail)
}

/// `STR_LOADAGENT_ERR_OPEN`, `STR_LOADAGENT_BIG_ERROR` and the like, for a file that cannot be read.
pub(crate) fn open_error_message(path: &Path, error: &FileError) -> (String, String) {
    let message = tr!("files-open-failed", path = path.display().to_string());
    let detail = match error {
        FileError::TooLarge { len, max } => {
            tr!("files-open-too-large", size = *len, max = *max)
        }
        other => other.to_string(),
    };
    (message, detail)
}

/// A file that could not be written. Nothing was changed on disk (ADR-0005).
pub(crate) fn save_error_message(path: &Path, error: &FileError) -> (String, String) {
    let message = tr!("files-save-failed", path = path.display().to_string());
    let detail = match error {
        FileError::ReadOnly => tr!("files-save-error-read-only").to_owned(),
        FileError::NoSpace { needed, available } => tr!(
            "files-save-error-no-space",
            needed = needed.div_ceil(1024 * 1024),
            available = available / (1024 * 1024),
        ),
        // ADR-0005 (2026-11-30): a huge file is never written into.
        FileError::NeedsTempFile => tr!("files-save-error-no-temp").to_owned(),
        // ADR-0005 (2026-11-29 addendum): the file was written into itself, after a copy.
        FileError::InPlace { cause, restore } => match restore {
            Restore::Done => tr!("files-save-error-put-back", cause = cause.to_string()),
            Restore::Failed { copy, error } => tr!(
                "files-save-error-damaged",
                cause = cause.to_string(),
                error = error.to_string(),
                copy = copy.display().to_string(),
            ),
        },
        other => tr!("files-save-error-other", reason = other.to_string()),
    };
    (message, detail)
}

#[cfg(test)]
mod tests {
    use matsu_core::buffer::Pos;

    use super::*;

    #[test]
    fn the_questions_name_the_document() {
        assert_eq!(document_title(None, None), "(無題)");
        assert_eq!(document_title(None, Some(3)), "(無題)3");
        assert_eq!(document_title(Some(Path::new("a.txt")), Some(3)), "a.txt");
        assert!(save_before_close_message("a.txt").starts_with("a.txt\nは変更されています"));
        assert!(reload_message("a.txt").contains("再ロード"));
        assert!(unify_line_endings_message("LF").contains("LF"));
    }

    #[test]
    fn the_unmappable_question_shows_the_first_place() {
        let c = UnmappableChar {
            pos: Pos::new(2, 6),
            col_utf16: 2,
            ch: '😀',
        };
        let (message, detail) = unmappable_message(Encoding::ShiftJis, Some(&c), 3);
        assert!(message.contains("SJIS"));
        assert!(detail.contains("3行 3桁"));
        assert!(detail.contains("U+1F600"));
        assert!(detail.contains("3 文字"));
    }

    #[test]
    fn a_write_into_the_file_that_failed_says_what_became_of_the_old_content() {
        let cause = || Box::new(FileError::Io(std::io::Error::other("disk full")));
        let done = FileError::InPlace {
            cause: cause(),
            restore: Restore::Done,
        };
        let (_, detail) = save_error_message(Path::new("a.txt"), &done);
        assert!(detail.contains("控えから元の内容に戻した"));
        let kept = FileError::InPlace {
            cause: cause(),
            restore: Restore::Failed {
                copy: Path::new("kept.tmp").to_path_buf(),
                error: std::io::Error::other("gone"),
            },
        };
        let (_, detail) = save_error_message(Path::new("a.txt"), &kept);
        assert!(detail.contains("kept.tmp") && !detail.contains("変わっていない"));
    }

    #[test]
    fn a_big_file_says_the_limit() {
        let e = FileError::TooLarge { len: 5, max: 4 };
        let (_, detail) = open_error_message(Path::new("big"), &e);
        assert!(detail.contains("大きすぎる"));
    }
}

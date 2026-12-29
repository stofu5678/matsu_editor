//! The questions and the error messages of the file flows.
//!
//! The texts follow Sakura's (`sakura_core/sakura_rc.rc`; each function names its string).

use std::path::Path;

use crate::boxes::BoxButton;
use gpui::{AsyncWindowContext, PromptLevel};
use matsu_core::encoding::Encoding;
use matsu_core::file::{FileError, Restore, UnmappableChar};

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
    format!("{title}\nは変更されています。 閉じる前に保存しますか？")
}

/// `STR_CHANGE_CHARSET`: asked before a document is closed whose text is unmodified but whose
/// encoding or BOM was changed.
pub(crate) fn charset_change_message(title: &str) -> String {
    format!(
        "{title}\nはテキストの変更は有りませんが、\n文字コードセットが変更されています。\n閉じる前に保存しますか？"
    )
}

/// `STR_ERR_CEDITVIEW_CMD29`: asked before reloading a modified file.
pub(crate) fn reload_message(title: &str) -> String {
    format!(
        "{title}\n\nこのファイルは変更されています。\n再ロードを行うと変更が失われますが、よろしいですか?"
    )
}

/// `STR_CODECHECKER_EOL_UNIFY`: asked when the line endings are mixed.
pub(crate) fn unify_line_endings_message(name: &str) -> String {
    format!("改行コードが混在しています。\n現在の入力改行コード {name} に統一しますか？")
}

/// `STR_CODECHECKER_CONFORM_LOSESOME`: asked when the encoding cannot write some characters.
/// `first` is the first of them; `total` counts all.
pub(crate) fn unmappable_message(
    encoding: Encoding,
    first: Option<&UnmappableChar>,
    total: usize,
) -> (String, String) {
    let message = format!(
        "文字エンコード {} で保存しようとしていますが、\n文字コード変換により一部の文字情報が失われます。\n保存処理を続行しますか？",
        encoding.combo_name()
    );
    let detail = match first {
        Some(c) => format!(
            "最初の場所 {}行 {}桁 文字[{}] U+{:04X}\n全部で {total} 文字\n「該当位置に移動」を選ぶと、保存せずにその場所へ移る",
            c.pos.line + 1,
            c.col_utf16 + 1,
            c.ch,
            u32::from(c.ch)
        ),
        None => format!("全部で {total} 文字"),
    };
    (message, detail)
}

/// `STR_LOADAGENT_ERR_OPEN`, `STR_LOADAGENT_BIG_ERROR` and the like, for a file that cannot be read.
pub(crate) fn open_error_message(path: &Path, error: &FileError) -> (String, String) {
    let message = format!("'{}'\nを開けませんでした。", path.display());
    let detail = match error {
        FileError::TooLarge { len, max } => {
            format!("ファイルが大きすぎる（{len} バイト。開けるのは {max} バイトまで）")
        }
        other => other.to_string(),
    };
    (message, detail)
}

/// A file that could not be written. Nothing was changed on disk (ADR-0005).
pub(crate) fn save_error_message(path: &Path, error: &FileError) -> (String, String) {
    let message = format!("'{}'\nを保存できませんでした。", path.display());
    let detail = match error {
        FileError::ReadOnly => "書き込みが禁止されている".to_owned(),
        FileError::NoSpace { needed, available } => format!(
            "ディスクの空き容量が足りない（最大 {} MiB 必要。空きは {} MiB）\n元のファイルは変わっていない",
            needed.div_ceil(1024 * 1024),
            available / (1024 * 1024)
        ),
        // ADR-0005 (2026-11-30): a huge file is never written into.
        FileError::NeedsTempFile => {
            "このファイルのフォルダーには一時ファイルを作れないので、保存できない（この保存は、巨大なファイルや、バイト列の書き出しのように、元のファイルの中へは書き込まない）\n元のファイルは変わっていない。別の名前で保存してください".to_owned()
        }
        // ADR-0005 (2026-11-29 addendum): the file was written into itself, after a copy.
        FileError::InPlace { cause, restore } => match restore {
            Restore::Done => format!(
                "書き込みに失敗した（{cause}）\n控えから元の内容に戻した。元のファイルは変わっていない"
            ),
            Restore::Failed { copy, error } => format!(
                "書き込みに失敗し（{cause}）、元に戻すことにも失敗した（{error}）\nファイルは壊れている可能性がある。元の内容の控えが次の場所に残っている\n{}",
                copy.display()
            ),
        },
        other => format!("{other}\n元のファイルは変わっていない"),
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

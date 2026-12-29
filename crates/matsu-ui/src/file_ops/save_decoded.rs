//! Saving decoded bytes to a file the user chooses: what `F_BASE64DECODE` and `F_UUDECODE` do
//! after the decoding (`Command_BASE64DECODE` and `Command_UUDECODE` in
//! `sakura_core/cmd/CViewCommander_Convert.cpp`).
//!
//! The bytes do not become the document: they are written as they are to the path of the save
//! dialog, and the document, its name and its modified state do not change.

use std::path::PathBuf;

use gpui::{AsyncWindowContext, Context, PromptLevel, Window};
use matsu_core::cursor::SelectionMode;
use matsu_core::file::{Preserve, write_bytes};
use matsu_i18n::tr;

use super::ask::tell;
use super::save::choose_path;
use super::start;
use crate::view::EditorView;

/// The selected text, with its line endings as they are (`GetSelectedDataSimple`). `None` without
/// a selection and for a rectangular selection, which is not supported yet (the commands do
/// nothing then).
pub(crate) fn selected_text(view: &EditorView, cx: &gpui::App) -> Option<String> {
    if view.cursor().mode() == SelectionMode::Rectangular {
        return None;
    }
    let (from, to) = view.cursor().selection()?;
    view.document().read(cx).doc().text_between(from, to).ok()
}

/// `STR_ERR_CEDITVIEW_CMD14` and `STR_ERR_CEDITVIEW_CMD16`.
fn write_error_message(path: &std::path::Path) -> String {
    tr!("files-write-failed", path = path.display().to_string())
}

/// The message and the detail of a write that failed. A folder that takes no temporary file is
/// told as the save tells it (`save_error_message`): this write never goes into the file.
fn write_error_text(
    path: &std::path::Path,
    error: &matsu_core::file::FileError,
) -> (String, String) {
    if matches!(error, matsu_core::file::FileError::NeedsTempFile) {
        return super::ask::save_error_message(path, error);
    }
    (write_error_message(path), error.to_string())
}

/// Asks for a path with the save dialog (suggesting `name`) and writes `data` to it. Cancelling
/// the dialog does nothing. A failed write shows an error.
pub(crate) fn save_bytes_as(
    view: &EditorView,
    name: String,
    data: Vec<u8>,
    window: &mut Window,
    cx: &mut Context<EditorView>,
) {
    let current = view
        .document()
        .read(cx)
        .path()
        .map(std::path::Path::to_path_buf);
    start(
        window,
        cx,
        async move |_view, cx: &mut AsyncWindowContext| {
            let Some(path) = choose_path(cx, current.as_deref(), Some(&name), None).await else {
                return;
            };
            write(cx, path, data).await;
        },
    );
}

/// Writes `data` to `path` as a save does (ADR-0005): an existing file is replaced only after the
/// new bytes are all on disk, so a failed write leaves it as it was. Sakura truncates the file
/// first (`CBinaryOutputStream`).
async fn write(cx: &mut AsyncWindowContext, path: PathBuf, data: Vec<u8>) {
    match write_bytes(&path, &data, Preserve::default()) {
        Ok(report) => {
            if let Some((message, detail)) = replace_warning_text(&path, &report) {
                tell(cx, PromptLevel::Warning, &message, Some(&detail)).await;
            }
        }
        Err(error) => {
            let (message, detail) = write_error_text(&path, &error);
            tell(cx, PromptLevel::Critical, &message, Some(&detail)).await;
        }
    }
}

/// The warning for a write that went through but could not do all of the replace (Windows): the
/// words of the save's notice (`replace_notes`). `None` when it did all.
fn replace_warning_text(
    path: &std::path::Path,
    report: &matsu_core::file::ReplaceReport,
) -> Option<(String, String)> {
    let notes = super::save::replace_notes(report);
    (!notes.is_empty()).then(|| {
        (
            tr!("files-save-done", path = path.display().to_string()),
            notes.join("\n"),
        )
    })
}

#[cfg(test)]
mod tests {
    use matsu_core::file::FileError;

    use super::*;

    #[test]
    fn a_write_that_lost_or_left_something_is_warned_about() {
        use matsu_core::file::ReplaceReport;
        let path = std::path::Path::new("out.bin");
        assert!(replace_warning_text(path, &ReplaceReport::default()).is_none());
        let report = ReplaceReport {
            attributes_lost: true,
            leftover: Some(PathBuf::from("out.tmp.old")),
        };
        let (message, detail) = replace_warning_text(path, &report).unwrap();
        assert!(message.contains("out.bin"));
        assert!(detail.contains("引き継げなかった") && detail.contains("out.tmp.old"));
    }

    #[test]
    fn a_folder_that_takes_no_temporary_file_is_told_in_the_words_of_the_save() {
        let path = std::path::Path::new("out.bin");
        let (message, detail) = write_error_text(path, &FileError::NeedsTempFile);
        assert!(message.contains("out.bin") && message.contains("保存できませんでした"));
        assert!(detail.contains("一時ファイルを作れない") && detail.contains("別の名前"));
        // Other errors keep the text of Sakura.
        let (message, _) = write_error_text(path, &FileError::ReadOnly);
        assert!(message.starts_with("ファイルの書き込みに失敗しました。"));
    }
}

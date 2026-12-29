//! The warnings before a file is opened (`CLoadAgent::OnCheckLoad`,
//! `sakura_core/agent/CLoadAgent.cpp`): the file is not there, the file cannot be read, and the
//! file is big (the check for reading needs the lock of the document, so `file_ops::load` runs it
//! between the other two).

use std::path::Path;

use gpui::{AsyncWindowContext, PromptLevel};
use matsu_i18n::tr;

use crate::boxes::BoxButton;
use crate::file_ops::ask::{confirm, tell};
use crate::file_ops::prefs::{FilePrefs, prefs};

const MB: u64 = 1 << 20;

/// The message of Sakura for a file that is not there (the string above `STR_LOADAGENT_BIG_WARNING` in `sakura_rc.rc`).
pub(crate) fn not_exist_message(path: &Path) -> String {
    tr!("files-open-not-exist", path = path.display().to_string())
}

/// `STR_LOADAGENT_BIG_WARNING`.
pub(crate) fn big_file_message(path: &Path, limit_mb: i32) -> String {
    tr!(
        "files-open-big-question",
        path = path.display().to_string(),
        size = limit_mb,
    )
}

/// Whether a file of `len` bytes is big enough to ask about. Sakura compares whole megabytes
/// (`nFileSize.QuadPart >> 20`), so 10 MB less one byte is 9 MB.
pub(crate) fn is_big(prefs: &FilePrefs, len: u64) -> bool {
    prefs.alert_if_large_file && (len / MB) >= u64::try_from(prefs.alert_file_size).unwrap_or(0)
}

/// Whether opening `path` needs one of the warnings. A fast path that opens a file without the
/// asynchronous flow of `load_here` uses it to leave the file to that flow.
pub(crate) fn needs_warning(cx: &gpui::App, path: &Path) -> bool {
    let prefs = prefs(cx);
    (prefs.alert_if_file_not_exist && !path.exists())
        || std::fs::metadata(path).is_ok_and(|meta| is_big(&prefs, meta.len()))
}

/// `STR_LOADAGENT_ERR_OPEN`: the file is there but this program may not read it.
pub(crate) fn unreadable_message(path: &Path) -> String {
    tr!("files-open-unreadable", path = path.display().to_string())
}

/// The first warning, in the order of `CLoadAgent::OnCheckLoad`: 開こうとしたファイルが存在しないとき
/// 警告する. A message only; the file is opened as a new one.
pub(crate) async fn warn_if_missing(cx: &mut AsyncWindowContext, path: &Path) {
    let prefs = cx.update(|_, app| prefs(app)).unwrap_or_default();
    if prefs.alert_if_file_not_exist && !path.exists() {
        tell(cx, PromptLevel::Info, &not_exist_message(path), None).await;
    }
}

/// The last warning: a big file. `false` if the user said not to open it.
pub(crate) async fn allow_size(cx: &mut AsyncWindowContext, path: &Path) -> bool {
    let prefs = cx.update(|_, app| prefs(app)).unwrap_or_default();
    if let Ok(meta) = std::fs::metadata(path)
        && is_big(&prefs, meta.len())
        && !confirm(
            cx,
            &big_file_message(path, prefs.alert_file_size),
            None,
            [tr!("files-open-big-yes"), tr!("files-open-big-no")].map(BoxButton::Other),
        )
        .await
    {
        return false;
    }
    true
}

/// The box for each file name of a launch that Windows does not allow (`CCommandLine`,
/// `STR_CMDLINE_PARSECMD1`), in the window that opened last. Sakura shows it while it reads the
/// command line, before any window; here the window is the place a box can be.
pub(crate) fn tell_invalid_names(cx: &mut gpui::App, names: &[String]) {
    if names.is_empty() {
        return;
    }
    let messages: Vec<String> = names
        .iter()
        .map(|name| crate::command_line::invalid_name_message(name))
        .collect();
    let Some((handle, _)) = crate::file_ops::windows::editors(cx).into_iter().last() else {
        return;
    };
    handle
        .update(cx, |_, window, cx| {
            // Detached because nothing else could own it: the boxes belong to no document or view, and
            // the launch that asked for them is over. The task is the window's (`Window::spawn`): it
            // ends when the last box is answered, and a window that closes first ends it (its
            // prompts and this task go with it).
            window
                .spawn(cx, async move |cx| {
                    for message in messages {
                        tell(cx, PromptLevel::Info, &message, None).await;
                    }
                })
                .detach();
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big(size: i32) -> FilePrefs {
        FilePrefs {
            alert_if_large_file: true,
            alert_file_size: size,
            ..FilePrefs::default()
        }
    }

    #[test]
    fn a_file_is_big_by_whole_megabytes() {
        assert!(!is_big(&big(10), 10 * MB - 1));
        assert!(is_big(&big(10), 10 * MB));
        assert!(is_big(&big(1), MB));
        assert!(
            !is_big(&FilePrefs::default(), 100 * MB),
            "the warning is off"
        );
    }

    #[test]
    fn the_messages_name_the_file_and_the_size() {
        assert!(not_exist_message(Path::new("a.txt")).starts_with("a.txt\nというファイル"));
        let text = big_file_message(Path::new("a.txt"), 10);
        assert!(text.contains("10MB以上"));
        assert_eq!(
            unreadable_message(Path::new("a.txt")),
            "'a.txt'\nというファイルを開けません。\n読み込みアクセス権がありません。"
        );
    }
}

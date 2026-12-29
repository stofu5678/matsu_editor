//! The widgets of the page 「プラグイン」 that the dialog has no control for: the list of the 40 slots
//! with the description of the selected plugin, and what the buttons do.
//!
//! The messages are Sakura's (`STR_PLGMGR_*` and `STR_PROPCOMPLG_*` of `sakura_core/sakura_rc.rc`).

use gpui::{
    AnyElement, App, ClickEvent, Context, InteractiveElement as _, IntoElement as _,
    ParentElement as _, PromptButton, PromptLevel, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{h_flex, v_flex};
use matsu_config::plugins::{DEFAULT_LANGUAGE, InstallError, RESERVED_CHARS, SearchDirs};
use matsu_i18n::{Key, key, tr};

use super::super::super::dialog::CommonSettingsDialog;
use super::super::super::model::Values;
use super::{confirm, rows};

pub(super) const ENABLE: &str = "enable_plugin";
pub(super) const OPEN_FOLDER: &str = "plugin_open_folder";
pub(super) const SEARCH_NEW: &str = "plugin_search_new";
pub(super) const REMOVE: &str = "plugin_remove";
pub(super) const RUN_TEST: &str = "plugin_run_test";
pub(super) const ENABLE_ONE: &str = "plugin_enable_one";
pub(super) const DISABLE_ONE: &str = "plugin_disable_one";
pub(super) const URL: &str = "plugin_url";
pub(super) const OPTION: &str = "plugin_option";
pub(super) const LIST: &str = "plugin_list";
pub(super) const SELECTED: &str = "plugin_selected";
/// What the user agreed to on this page and `plugins.ini` does not have yet ([`rows::Agreed`]).
pub(super) const AGREED: &str = "plugin_agreed";

const SELECTED_BG: u32 = 0x2f6fd0;
const BORDER: u32 = 0xaaaaaa;
const HEADING_BG: u32 = 0xe6e6e6;
const ROW_HEIGHT: f32 = 20.0;
const LABEL_WIDTH: f32 = 80.0;

/// The row that is selected, if any.
fn selected_row(values: &Values) -> Option<&rows::Row> {
    let index = usize::try_from(values.int(SELECTED)).ok()?;
    values.rows(LIST).get(index)
}

/// The agreements made on this page.
fn agreed_of(values: &Values) -> rows::Agreed {
    rows::Agreed::from_rows(values.rows(AGREED))
}

/// 新規プラグインを追加 can be used while the plugins are switched on (`EnablePluginPropInput`).
pub(super) fn enabled(values: &Values) -> bool {
    values.bool(ENABLE)
}

/// 削除 can be used on a slot that has a plugin (`IDC_PLUGIN_Remove`).
pub(super) fn can_remove(values: &Values) -> bool {
    selected_row(values).is_some_and(rows::has_plugin)
}

/// 有効にする can be used on a plugin that MATSU can run and that is not enabled (or was enabled and
/// has changed).
pub(super) fn can_enable(values: &Values) -> bool {
    // A plugin that three failures stopped can be enabled again: it is not "on" then.
    selected_row(values)
        .is_some_and(|row| rows::can_enable(row) && rows::standing(row) != rows::Standing::On)
}

/// 無効にする can be used on a plugin that is enabled, or stopped for a change.
pub(super) fn can_disable(values: &Values) -> bool {
    selected_row(values)
        .is_some_and(|row| rows::has_plugin(row) && rows::agreement(row) != rows::Agreement::Off)
}

/// 試しに実行 can be used on a plugin that can run and that has a command.
pub(super) fn can_run_test(values: &Values) -> bool {
    selected_row(values).is_some_and(|row| {
        rows::can_enable(row) && row[rows::COMMANDS].parse::<usize>().is_ok_and(|n| n > 0)
    })
}

/// 設定 can be used on a plugin that the user enabled and that has options (`IDC_PLUGIN_OPTION`:
/// the plugin is loaded and `m_options.size() > 0`).
pub(super) fn can_open_options(values: &Values) -> bool {
    selected_row(values).is_some_and(|row| {
        rows::can_enable(row)
            && rows::standing(row) == rows::Standing::On
            && row
                .get(rows::OPTIONS)
                .and_then(|n| n.parse::<usize>().ok())
                .is_some_and(|n| n > 0)
    })
}

/// 設定 (`IDC_PLUGIN_OPTION`): the dialog of the options of the plugin.
pub(super) fn open_options(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(row) = selected_row(dialog.values()).filter(|_| can_open_options(dialog.values()))
    else {
        return;
    };
    let folder = row[rows::FOLDER].clone();
    let opened =
        super::search_dirs(cx).is_some_and(|dirs| crate::plugin_options::open(cx, &dirs, &folder));
    if !opened {
        // `STR_PROPCOMPLG_ERR1`
        notice(window, cx, tr!("settings-plugin-cannot-set-options"));
    }
}

/// 配布元 can be used on a plugin that has a web address. Only `http` and `https` are opened: a
/// `plugin.def` is a file from somewhere else, and other kinds of address start programs.
pub(super) fn can_open_url(values: &Values) -> bool {
    selected_row(values)
        .and_then(|row| row.get(rows::URL))
        .is_some_and(|url| web_address(url))
}

pub(super) fn web_address(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

/// The list (`IDC_PLUGINLIST`) with the description, the author and the version of the plugin that
/// is selected (`IDC_LABEL_PLUGIN_Description` and the like).
pub(super) fn draw(
    dialog: &CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) -> AnyElement {
    let spec = rows::spec();
    let values = dialog.values();
    let selected = usize::try_from(values.int(SELECTED)).ok();
    let width = |percent: u32| gpui::relative(percent as f32 / 100.);
    let heading = h_flex()
        .bg(rgb(HEADING_BG))
        .border_b_1()
        .border_color(rgb(BORDER))
        .children(
            spec.columns
                .iter()
                .filter(|c| c.width > 0)
                .map(|c| div().w(width(c.width)).px_1().child(c.title.text())),
        );
    let body: Vec<AnyElement> = values
        .rows(LIST)
        .iter()
        .enumerate()
        .map(|(index, row)| {
            h_flex()
                .id(SharedString::from(format!("plugin-row-{index}")))
                .h(px(ROW_HEIGHT))
                .items_center()
                .cursor_pointer()
                .when(selected == Some(index), |d| {
                    d.bg(rgb(SELECTED_BG)).text_color(rgb(0xffffff))
                })
                .children(
                    spec.columns
                        .iter()
                        .zip(row)
                        .enumerate()
                        .filter(|(_, (c, _))| c.width > 0)
                        .map(|(column, (c, text))| {
                            // The words of the state are made now, from what the row is.
                            let text = if column == rows::STATE {
                                rows::shown_state(row)
                            } else {
                                text.clone()
                            };
                            div()
                                .w(width(c.width))
                                .px_1()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(text)
                        }),
                )
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    select(this, index, cx);
                    // `NM_DBLCLK`: a double click does what 設定 does.
                    if event.click_count() >= 2 && can_open_options(this.values()) {
                        open_options(this, window, cx);
                    }
                }))
                .into_any_element()
        })
        .collect();
    let detail = |label: Key, column: usize| {
        let text = selected_row(values)
            .and_then(|row| row.get(column))
            .cloned()
            .unwrap_or_default();
        h_flex()
            .h(px(ROW_HEIGHT))
            .child(div().w(px(LABEL_WIDTH)).child(label.text()))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(text),
            )
    };
    v_flex()
        .gap_2()
        .child(
            v_flex()
                .id("plugin-list")
                .h(px(180.))
                .bg(rgb(0xffffff))
                .border_1()
                .border_color(rgb(BORDER))
                .child(heading)
                .child(
                    v_flex()
                        .id("plugin-list-rows")
                        .flex_1()
                        .overflow_y_scroll()
                        .children(body),
                ),
        )
        .child(
            v_flex()
                .child(detail(
                    key!("settings-plugin-description"),
                    rows::DESCRIPTION,
                ))
                .child(detail(key!("settings-plugin-author"), rows::AUTHOR))
                .child(detail(key!("settings-plugin-version"), rows::VERSION)),
        )
        .into_any_element()
}

/// A row is selected.
pub(super) fn select(
    dialog: &mut CommonSettingsDialog,
    index: usize,
    cx: &mut Context<CommonSettingsDialog>,
) {
    if index < dialog.values().rows(LIST).len() {
        dialog.set_int(SELECTED, i32::try_from(index).unwrap_or(-1), cx);
    }
}

/// Says something with one button (`InfoMessage`, `WarningMessage`). Nobody waits for the answer.
pub(super) fn notice(window: &mut Window, cx: &mut App, message: &str) {
    crate::boxes::tell(window, PromptLevel::Info, message, None, cx);
}

/// Asks with the buttons `choices` and キャンセル, which is the last one. As `boxes::ok_or_cancel`, it says which button
/// is the cancel button and does not leave that to the label, which is in the language of the program.
fn ask_or_cancel(
    window: &mut Window,
    message: &str,
    detail: &str,
    choices: &[&str],
    cx: &mut App,
) -> impl Future<Output = Result<usize, crate::boxes::Closed>> + use<> {
    let cancel = tr!("common-box-cancel");
    let mut buttons: Vec<PromptButton> = choices.iter().map(|c| PromptButton::new(*c)).collect();
    buttons.push(if cfg!(windows) {
        PromptButton::cancel(cancel)
    } else {
        PromptButton::new(cancel)
    });
    let answer = window.prompt(PromptLevel::Info, message, Some(detail), &buttons, cx);
    async move { answer.await.map_err(|_| crate::boxes::Closed) }
}

/// Why the files of a plugin could not be compared with the ones that the user agreed to.
fn files_unreadable(error: &std::io::Error) -> String {
    tr!(
        "settings-plugin-files-unreadable",
        reason = error.to_string(),
    )
}

/// `STR_PLGMGR_INST_*`: why a plugin was not registered.
pub(super) fn install_error_text(error: &InstallError) -> String {
    match error {
        InstallError::NoDefinition => tr!("settings-plugin-error-no-definition").into(),
        InstallError::NoId => tr!("settings-plugin-error-no-id").into(),
        InstallError::ReservedChar(_) => {
            let list: String = RESERVED_CHARS.chars().filter(|c| *c != '\t').collect();
            tr!("settings-plugin-error-reserved-char", characters = list)
        }
        InstallError::IdStartsWithDigit => tr!("settings-plugin-error-id-digit").into(),
        InstallError::IdTooLong => tr!("settings-plugin-error-id-too-long").into(),
        InstallError::FolderNameTooLong => tr!("settings-plugin-error-folder-too-long").into(),
        InstallError::TableFull => tr!("settings-plugin-error-table-full").into(),
        InstallError::SameId { .. } => tr!("settings-plugin-error-same-id").into(),
    }
}

/// The table as the list now has it.
fn settings_of(dialog: &CommonSettingsDialog) -> matsu_config::plugins::PluginSettings {
    rows::settings_of(dialog.values().rows(LIST), dialog.values().bool(ENABLE))
}

/// Registers the plugin in `folder` and puts it in the list (`InstallPlugin`). `replace` answers the
/// question of a plugin with the same ID; with `false` the error says which folder it is.
pub(super) fn add_folder(
    dialog: &mut CommonSettingsDialog,
    dirs: &SearchDirs,
    folder: &str,
    replace: bool,
    cx: &mut Context<CommonSettingsDialog>,
) -> Result<usize, InstallError> {
    let mut settings = settings_of(dialog);
    let index = settings.install(dirs, folder, replace)?;
    // Only the slot that changed: the other rows keep what the user did to them in this dialog.
    let mut list = dialog.values().rows(LIST).to_vec();
    let consent = rows::consent_of(Some(dirs));
    list[index] = rows::row_of(index, &settings.table[index], Some(dirs), &consent);
    // A plugin that is added is off until the user enables it, also when the folder was enabled
    // before (and removed in this dialog): adding must not bring an agreement back.
    let mut agreed = agreed_of(dialog.values());
    rows::set_consent(&mut list[index], &mut agreed, false, "");
    dialog.set_rows(LIST, list, cx);
    dialog.set_rows(AGREED, agreed.into_rows(), cx);
    select(dialog, index, cx);
    Ok(index)
}

/// 新規プラグインを追加 (`CPluginManager::SearchNewPlugin`): looks for folders that have a
/// `plugin.def` and are not registered, and asks about each one.
pub(super) fn search_new(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(dirs) = super::search_dirs(cx) else {
        notice(window, cx, tr!("settings-plugin-no-folder"));
        return;
    };
    if !dirs.ensure_user_dir() {
        // `STR_PLGMGR_FOLDER`
        notice(window, cx, tr!("settings-plugin-cannot-create-folder"));
        return;
    }
    let found = dirs.find_new(&settings_of(dialog));
    if found.is_empty() {
        // `STR_PLGMGR_NEWPLUGIN`
        notice(window, cx, tr!("settings-plugin-nothing-new"));
        return;
    }
    cx.spawn_in(window, async move |this, cx| {
        for folder in found {
            // `STR_PLGMGR_INSTALL` (`Select3Message`), with what ADR-0026 says the user must see.
            let question = tr!("settings-plugin-add-question", folder = folder.as_str());
            let detail = describe_folder(&dirs, &folder);
            let Ok(answer) = this.update_in(cx, |_, window, cx| {
                ask_or_cancel(
                    window,
                    &question,
                    &detail,
                    &[
                        tr!("settings-plugin-box-add"),
                        tr!("settings-plugin-box-skip"),
                    ],
                    cx,
                )
            }) else {
                return;
            };
            match answer.await {
                Ok(0) => {}
                Ok(1) => continue,
                _ => {
                    this.update_in(cx, |_, window, cx| {
                        notice(window, cx, tr!("settings-plugin-canceled"));
                    })
                    .ok();
                    return;
                }
            }
            let mut result = this
                .update_in(cx, |this, _, cx| {
                    add_folder(this, &dirs, &folder, false, cx)
                })
                .map_err(|_| ());
            if let Ok(Err(InstallError::SameId { folder: old })) = &result {
                // `STR_PLGMGR_INST_NAME`
                let question = tr!(
                    "settings-plugin-same-id-question",
                    new = folder.as_str(),
                    old = old.as_str(),
                );
                let Ok(answer) = this.update_in(cx, |_, window, cx| {
                    crate::boxes::prompt(
                        window,
                        PromptLevel::Info,
                        &question,
                        None,
                        &[
                            tr!("settings-plugin-box-yes"),
                            tr!("settings-plugin-box-no"),
                        ],
                        cx,
                    )
                }) else {
                    return;
                };
                result = if let Ok(0) = answer.await {
                    this.update_in(cx, |this, _, cx| add_folder(this, &dirs, &folder, true, cx))
                        .map_err(|_| ())
                } else {
                    continue;
                };
            }
            if let Ok(Err(error)) = result {
                // `STR_PLGMGR_INSTALL_ERR`
                let message = tr!(
                    "settings-plugin-not-installed",
                    folder = folder,
                    reason = install_error_text(&error),
                );
                this.update_in(cx, |_, window, cx| notice(window, cx, &message))
                    .ok();
            }
        }
    })
    .detach();
}

/// The confirmation text of the plugin in `folder`.
fn describe_folder(dirs: &SearchDirs, folder: &str) -> String {
    match dirs.load_def(folder, DEFAULT_LANGUAGE) {
        Some(def) => confirm::describe(&def, dirs.plugin_dir(folder).as_deref()),
        None => tr!("settings-plugin-definition-unreadable").to_owned(),
    }
}

/// 有効にする: shows the confirmation screen; when the user agrees, the plugin is enabled with the
/// files as they are now. `plugins.ini` is written when OK is pressed.
pub(super) fn enable_selected(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(index) = usize::try_from(dialog.values().int(SELECTED)).ok() else {
        return;
    };
    let Some(row) = selected_row(dialog.values()).filter(|row| rows::can_enable(row)) else {
        return;
    };
    let folder = row[rows::FOLDER].clone();
    let Some(dirs) = super::search_dirs(cx) else {
        return;
    };
    let name = row[rows::NAME].clone();
    // The files are read before the screen is shown, and again when the user agrees: a plugin
    // that was changed or replaced in between is not enabled on the strength of the old screen.
    let Some(dir) = dirs.plugin_dir(&folder) else {
        notice(window, cx, tr!("settings-plugin-folder-not-found"));
        return;
    };
    let shown = match matsu_config::plugins::consent::fingerprint(&dir) {
        Ok(files) => files,
        Err(error) => {
            notice(window, cx, &files_unreadable(&error));
            return;
        }
    };
    let detail = describe_folder(&dirs, &folder);
    let answer = ask_or_cancel(
        window,
        &tr!("settings-plugin-enable-question", name = name),
        &detail,
        &[tr!("settings-plugin-box-enable")],
        cx,
    );
    cx.spawn_in(window, async move |this, cx| {
        if let Ok(0) = answer.await {
            this.update_in(cx, |this, window, cx| {
                if let Err(message) = enable_row_checked(this, index, &dirs, Some(&shown), cx) {
                    notice(window, cx, &message);
                }
            })
            .ok();
        }
    })
    .detach();
}

/// Marks the plugin of the row `index` as enabled with the files that are there now.
#[cfg(test)]
pub(super) fn enable_row(
    dialog: &mut CommonSettingsDialog,
    index: usize,
    dirs: &SearchDirs,
    cx: &mut Context<CommonSettingsDialog>,
) -> Result<(), String> {
    enable_row_checked(dialog, index, dirs, None, cx)
}

/// Like [`enable_row`]; when `shown` is given, the files must be the ones that the user was
/// shown, and a plugin that has changed since is refused.
pub(super) fn enable_row_checked(
    dialog: &mut CommonSettingsDialog,
    index: usize,
    dirs: &SearchDirs,
    shown: Option<&[matsu_config::plugins::consent::FileHash]>,
    cx: &mut Context<CommonSettingsDialog>,
) -> Result<(), String> {
    let mut list = dialog.values().rows(LIST).to_vec();
    let Some(row) = list.get_mut(index).filter(|row| rows::can_enable(row)) else {
        return Ok(());
    };
    let dir = dirs
        .plugin_dir(&row[rows::FOLDER])
        .ok_or_else(|| tr!("settings-plugin-folder-not-found"))?;
    let files = matsu_config::plugins::consent::fingerprint(&dir)
        .map_err(|error| files_unreadable(&error))?;
    if shown.is_some_and(|shown| shown != files) {
        return Err(tr!("settings-plugin-files-changed").into());
    }
    crate::macros::plugin_call::reset(cx, &row[rows::ID].clone());
    let mut agreed = agreed_of(dialog.values());
    rows::set_consent(
        row,
        &mut agreed,
        true,
        &matsu_config::plugins::consent::manifest_text(&files),
    );
    dialog.set_rows(LIST, list, cx);
    dialog.set_rows(AGREED, agreed.into_rows(), cx);
    Ok(())
}

/// 無効にする: the plugin does not run; the record of the agreement is removed when OK is pressed.
pub(super) fn disable_selected(
    dialog: &mut CommonSettingsDialog,
    _: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(index) = usize::try_from(dialog.values().int(SELECTED)).ok() else {
        return;
    };
    let mut list = dialog.values().rows(LIST).to_vec();
    if let Some(row) = list.get_mut(index).filter(|row| rows::has_plugin(row)) {
        let mut agreed = agreed_of(dialog.values());
        rows::set_consent(row, &mut agreed, false, "");
        dialog.set_rows(LIST, list, cx);
        dialog.set_rows(AGREED, agreed.into_rows(), cx);
    }
}

/// 削除 (`UninstallPlugin`): the slot is emptied, except for its ID.
pub(super) fn remove_selected(
    dialog: &mut CommonSettingsDialog,
    dirs: Option<&SearchDirs>,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(index) = usize::try_from(dialog.values().int(SELECTED)).ok() else {
        return;
    };
    let mut list = dialog.values().rows(LIST).to_vec();
    if !list.get(index).is_some_and(rows::has_plugin) {
        return;
    }
    let mut agreed = agreed_of(dialog.values());
    rows::uninstall(&mut list, &mut agreed, index, dirs);
    dialog.set_rows(LIST, list, cx);
    dialog.set_rows(AGREED, agreed.into_rows(), cx);
}

/// 削除 asks first (`STR_PROPCOMPLG_DELETE`, with the name of the folder).
pub(super) fn remove(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(row) = selected_row(dialog.values()).filter(|row| rows::has_plugin(row)) else {
        return;
    };
    let question = tr!(
        "settings-plugin-remove-question",
        folder = row[rows::FOLDER].as_str(),
    );
    let answer = crate::boxes::prompt(
        window,
        PromptLevel::Info,
        &question,
        None,
        &[
            tr!("settings-plugin-box-yes"),
            tr!("settings-plugin-box-no"),
        ],
        cx,
    );
    cx.spawn_in(window, async move |this, cx| {
        if let Ok(0) = answer.await {
            this.update_in(cx, |this, _, cx| {
                let dirs = super::search_dirs(cx);
                remove_selected(this, dirs.as_ref(), cx);
            })
            .ok();
        }
    })
    .detach();
}

/// フォルダーを開く (`IDC_PLUGIN_OpenFolder`): the folder `plugins\` next to the settings file.
pub(super) fn open_folder(
    _: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    match super::search_dirs(cx) {
        Some(dirs) if dirs.ensure_user_dir() => cx.open_with_system(&dirs.user),
        _ => notice(window, cx, tr!("settings-plugin-cannot-create-folder")),
    }
}

/// 試しに実行: runs the first command of the plugin on the document of the window that opened
/// the settings. The plugin has to be saved, enabled and unchanged (OK first). The commands of the
/// menus and the keys come later (ADR-0026, PR 4); this is the way to see a plugin run until then.
pub(super) fn run_test(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let Some(row) = selected_row(dialog.values()).filter(|row| rows::can_enable(row)) else {
        return;
    };
    let folder = row[rows::FOLDER].clone();
    let Some(dirs) = super::search_dirs(cx) else {
        return;
    };
    let editor = dialog
        .opener()
        .and_then(|handle| crate::file_ops::windows::workspace_of(cx, handle))
        .map(|workspace| workspace.read(cx).editor().clone());
    let Some(editor) = editor else {
        notice(window, cx, tr!("settings-plugin-test-no-window"));
        return;
    };
    let saved = crate::doc_types::with_user(cx, crate::plugin_commands::settings_of).enabled;
    if let Some(message) = enable_words(enabled(dialog.values()), saved) {
        notice(window, cx, message);
        return;
    }
    match crate::macros::plugin_call::prepare_command(cx, &dirs, &folder, 1) {
        Ok(prepared) => {
            crate::macros::plugin_call::run(&editor, prepared, cx);
        }
        Err(message) => {
            notice(window, cx, &message);
            // A refusal for changed files: the list says so too.
            refresh_states(dialog, cx);
        }
    }
}

/// Why 試しに実行 cannot start because of the check box 「プラグインを有効にする」: it is not
/// checked on the page, or it is checked but not saved yet (the host reads the saved setting).
pub(super) fn enable_words(checked: bool, saved: bool) -> Option<&'static str> {
    match (checked, saved) {
        (false, _) => Some(tr!("settings-plugin-test-not-enabled")),
        (true, false) => Some(tr!("settings-plugin-test-not-saved")),
        (true, true) => None,
    }
}

/// Sets the 状態 of the list against the folders as they are now (the page was loaded earlier).
pub(super) fn refresh_states(
    dialog: &mut CommonSettingsDialog,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let dirs = super::search_dirs(cx);
    let saved = rows::consent_of(dirs.as_ref());
    let mut list = dialog.values().rows(LIST).to_vec();
    if rows::refresh_consent(
        &mut list,
        dialog.values().rows(AGREED),
        dirs.as_ref(),
        &saved,
    ) {
        dialog.set_rows(LIST, list, cx);
    }
}

/// 配布元 (`IDC_PLUGIN_URL`): the address of the plugin in the browser.
pub(super) fn open_url(
    dialog: &mut CommonSettingsDialog,
    _: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    let url = selected_row(dialog.values())
        .and_then(|row| row.get(rows::URL))
        .map(|url| url.trim().to_owned())
        .filter(|url| web_address(url));
    if let Some(url) = url {
        cx.open_url(&url);
    }
}

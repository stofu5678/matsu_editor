//! 「プラグイン」: `IDD_PROP_PLUGIN` (`sakura_core/sakura_rc.rc`), `CPropPlugin`
//! (`sakura_core/prop/CPropComPlugin.cpp`), ADR-0026.
//!
//! The page switches the plugins on (`EnablePlugin`), lists the 40 slots of the plugin table
//! (`[Plugin]` of the settings file: `P[nn].Name`, `.Id`, `.CmdNum`), adds the plugin folders that
//! it finds in `plugins\` (新規プラグインを追加, `CPluginManager::SearchNewPlugin`) and removes a
//! plugin from the table (削除, `UninstallPlugin`). OK writes the section `[Plugin]` under the lock of
//! the settings file; the rest of the file stays.
//!
//! * [`rows`]: the rows of the list, how they are made from the table and the folders, and how
//!   the table is made from them.
//! * [`list`]: the widgets: the list with the description of the selected plugin, and the buttons.
//!
//! The plugins run (ADR-0026): the host, the consent screen and the jacks are in `matsu-plugin` and
//! the modules that use it. The state 「登録済み」 says that the plugin is in the table and its folder
//! is there, and the states for what MATSU cannot run (「VBScript は使えません」, 「DLL プラグインは使えません」) follow
//! ADR-0026, chapter 1.
//!
//! 設定 opens the dialog of the options of the plugin ([`crate::plugin_options`]).
//!
//! ZIPプラグインを導入 and ReadMe are in [`zip_install`] (ADR-0026, PR 11).

mod confirm;
mod list;
pub(in crate::common_settings) mod rows;
mod zip_install;

use gpui::App;
use matsu_config::plugins::{SearchDirs, set_search_dirs};
use matsu_i18n::key;

use super::super::Env;
use super::super::label::{Choices, Label};
use super::super::model::{Control, Item, Values};

/// The folders of the plugins for the settings file and the executable of this application.
pub(in crate::common_settings) fn search_dirs(cx: &App) -> Option<SearchDirs> {
    let settings = crate::doc_types::with_user(cx, crate::settings::history_file)?;
    Some(SearchDirs::new(
        &settings,
        crate::support::help::exe_dir().as_deref(),
    ))
}

/// Tells the loader of the page where the plugins are (the loader gets only the settings file).
/// Call it before the values of the page are loaded.
pub(in crate::common_settings) fn refresh_dirs(cx: &App) {
    set_search_dirs(search_dirs(cx));
}

/// The page is shown: the 状態 of the list is set against the folders as they are now.
pub(in crate::common_settings) fn page_shown(
    dialog: &mut super::super::dialog::CommonSettingsDialog,
    cx: &mut gpui::Context<super::super::dialog::CommonSettingsDialog>,
) {
    list::refresh_states(dialog, cx);
}

/// `IDD_PROP_PLUGIN`. The controls with the prefix `plugin_` hold only the state of the page.
pub(in crate::common_settings) fn items() -> Option<Vec<Item>> {
    Some(vec![
        Item::Row(vec![
            Control::check(
                list::ENABLE,
                key!("settings-plugin-enable"),
                "EnablePlugin",
                false,
            )
            .in_section(matsu_config::plugins::SECTION)
            .into(),
            Control::button(
                list::OPEN_FOLDER,
                key!("settings-plugin-open-folder"),
                list::open_folder,
            )
            .into(),
            Control::button(
                list::SEARCH_NEW,
                key!("settings-plugin-search-new"),
                list::search_new,
            )
            .when(list::enabled)
            .into(),
            Control::button(
                zip_install::INSTALL_ZIP,
                key!("settings-plugin-install-zip"),
                zip_install::install_zip,
            )
            .when(list::enabled)
            .into(),
        ]),
        Item::label(key!("settings-plugin-list")),
        Item::Custom(list::draw),
        Item::Row(vec![
            Control::button(
                list::ENABLE_ONE,
                key!("settings-plugin-enable-one"),
                list::enable_selected,
            )
            .when(list::can_enable)
            .into(),
            Control::button(
                list::DISABLE_ONE,
                key!("settings-plugin-disable-one"),
                list::disable_selected,
            )
            .when(list::can_disable)
            .into(),
            Control::button(
                list::RUN_TEST,
                key!("settings-plugin-run-test"),
                list::run_test,
            )
            .when(list::can_run_test)
            .into(),
            Control::button(list::REMOVE, key!("settings-plugin-remove"), list::remove)
                .when(list::can_remove)
                .into(),
            Control::button(
                list::OPTION,
                key!("settings-plugin-option"),
                list::open_options,
            )
            .when(list::can_open_options)
            .into(),
            Control::button(
                zip_install::README,
                key!("settings-plugin-readme"),
                zip_install::open_readme,
            )
            .when(zip_install::can_open_readme)
            .into(),
            Control::button(list::URL, key!("settings-plugin-url"), list::open_url)
                .when(list::can_open_url)
                .into(),
        ]),
        // The state of the list: the slots (kept in the file as `[Plugin]`), and the row that is
        // selected (-1: none).
        Item::Hidden(vec![
            Control::choice(list::SELECTED, Label::Empty, "", -1, Choices::NONE),
            Control::table(list::LIST, Label::Empty, rows::spec())
                .named(key!("settings-plugin-list")),
            // What the user agreed to on this page; OK writes it to `plugins.ini` (not to `matsu.ini`).
            Control::table(list::AGREED, Label::Empty, rows::agreed_spec())
                .named(key!("settings-plugin-agreed")),
        ]),
    ])
}

/// What OK does besides writing `matsu.ini`: writes `plugins.ini`, the record of what the user
/// enabled (ADR-0026, chapter 5). `before` is `None` when the application starts, and nothing is
/// written then. Nothing runs the plugins yet, so the windows have nothing to be told.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, before: Option<&Values>) {
    if before.is_none() {
        return;
    }
    let Some(dirs) = search_dirs(env.cx) else {
        return;
    };
    // A plugin that is off or gone (or all of them, when plugins are switched off) stops running;
    // its process ends.
    let all_off = !after.bool(list::ENABLE);
    for row in after.rows(list::LIST) {
        let id = row[rows::ID].as_str();
        if !id.is_empty()
            && (all_off
                || rows::agreement(row) == rows::Agreement::Off
                || row[rows::CODE] == "deleted")
        {
            crate::macros::plugin_call::shutdown(env.cx, id);
        }
    }
    let path = dirs.consent_file();
    let mut file = matsu_config::plugins::consent::ConsentFile::load(&path);
    if rows::write_consent(after.rows(list::LIST), after.rows(list::AGREED), &mut file) {
        // A file that cannot be written leaves the choice for this session only, as the settings do.
        let _ = file.save(&path);
    }
}

#[cfg(test)]
mod tests;

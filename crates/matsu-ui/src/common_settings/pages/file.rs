//! 「ファイル」: `IDD_PROP_FILE` (`sakura_core/sakura_rc.rc`), `CPropFile`
//! (`sakura_core/prop/CPropComFile.cpp`).
//!
//! Live: saving an unmodified document, the three options of the history (the caret, the
//! bookmarks and the question about the encoding of last time), the drop options, which the
//! drop of files on a window reads from the settings, the watching of changes, the files that
//! cannot be written, the automatic save and the two warnings before a file is opened
//! (`crate::file_watch`), the file types of the save dialog (`crate::file_dialog::save_types`), the
//! decoding of MIME headers of ISO-2022-JP files and the lock of the open files
//! (`crate::file_ops::lock`).

use matsu_i18n::{Key, key};

use super::super::Env;
use super::super::label::Label;
use super::super::model::{Control, Item, Values};
use crate::file_ops::prefs::FilePrefs;
use crate::history::HistoryOptions;

/// `SHAREMODE_NOT_EXCLUSIVE`, `SHAREMODE_DENY_WRITE`, `SHAREMODE_DENY_READWRITE` (`nFileShareMode`),
/// with the names of `STR_EXCLU_*`.
const SHARE_MODES: &[(Key, i32)] = &[
    (key!("settings-file-share-mode-none"), 0),
    (key!("settings-file-share-mode-deny-write"), 1),
    (key!("settings-file-share-mode-deny-read-write"), 2),
];

/// `BKUP_AUTO`: the bit of `bBackUpType2_Opt1` that turns the automatic save on
/// (`CommonSetting_Backup::IsAutoBackupEnabled`), and the default of the whole number
/// (`BKUP_YEAR | BKUP_MONTH | BKUP_DAY`).
const BKUP_AUTO: i32 = 64;
const BACKUP_OPT1_DEFAULT: i32 = 32 | 16 | 8;

/// `EnableFilePropInput`: the delay is edited only while the lock is off and the watching is on.
fn watching(values: &Values) -> bool {
    values.int("file_share_mode") == 0 && values.bool("check_file_time_stamp")
}

/// `EnableFilePropInput`: the watching is chosen only while the lock is off.
fn no_lock(values: &Values) -> bool {
    values.int("file_share_mode") == 0
}

/// `EnableFilePropInput`: the interval is edited only while the automatic save is on.
fn auto_save_is_on(values: &Values) -> bool {
    values.bool("auto_save")
}

/// The question about hot exit is asked only while the copies are kept (ADR-0022).
fn unsaved_is_kept(values: &Values) -> bool {
    values.bool("keep_unsaved")
}

/// `EnableFilePropInput`: the number of files is edited only while 「閉じて開く」 is off.
fn drop_opens_many(values: &Values) -> bool {
    !values.bool("drop_file_and_close")
}

/// `EnableFilePropInput`: the size is edited only while the warning is on.
fn large_file_is_warned(values: &Values) -> bool {
    values.bool("alert_if_large_file")
}

pub(in crate::common_settings) fn items() -> Vec<Item> {
    vec![
        Item::Columns(vec![
            vec![Item::group(
                key!("settings-file-group-share"),
                vec![
                    Control::choice(
                        "file_share_mode",
                        key!("settings-file-share-mode"),
                        "nFileShareMode",
                        0,
                        SHARE_MODES,
                    )
                    .into(),
                    Item::Row(vec![
                        Control::check(
                            "check_file_time_stamp",
                            key!("settings-file-check-file-time-stamp"),
                            "bCheckFileTimeStamp",
                            true,
                        )
                        .when(no_lock)
                        .into(),
                        Control::number(
                            "autoload_delay",
                            key!("settings-file-autoload-delay"),
                            "nAutoloadDelay",
                            0,
                            0,
                            i16::MAX as i32,
                        )
                        .spin()
                        .when(watching)
                        .into(),
                    ]),
                    Control::check(
                        "uneditable_if_unwritable",
                        key!("settings-file-uneditable-if-unwritable"),
                        "bUneditableIfUnwritable",
                        true,
                    )
                    .into(),
                ],
            )],
            vec![Item::group(
                key!("settings-file-group-save"),
                vec![
                    Control::check(
                        "enable_unmodified_overwrite",
                        key!("settings-file-enable-unmodified-overwrite"),
                        "bEnableUnmodifiedOverwrite",
                        false,
                    )
                    .into(),
                    Control::flag(
                        "auto_save",
                        key!("settings-file-auto-save"),
                        "bBackUpType2_Opt1",
                        BKUP_AUTO,
                        BACKUP_OPT1_DEFAULT,
                    )
                    .into(),
                    Item::Row(vec![
                        Control::number(
                            "auto_save_interval",
                            key!("settings-file-auto-save-interval-before"),
                            "bBackUpType2_Opt3",
                            5,
                            1,
                            35791,
                        )
                        .spin_range(1, i16::MAX as i32)
                        .when(auto_save_is_on)
                        .into(),
                        Item::label(key!("settings-file-auto-save-interval-after")),
                    ]),
                    // Not Sakura's (ADR-0022): the section [MATSU] is MATSU Editor's own.
                    Control::check(
                        "keep_unsaved",
                        key!("settings-file-keep-unsaved"),
                        crate::unsaved::prefs::KEY_KEEP,
                        true,
                    )
                    .in_section(crate::unsaved::prefs::SECTION)
                    .into(),
                    Control::check(
                        "keep_unsaved_no_ask",
                        key!("settings-file-keep-unsaved-no-ask"),
                        crate::unsaved::prefs::KEY_NO_ASK,
                        false,
                    )
                    .in_section(crate::unsaved::prefs::SECTION)
                    .when(unsaved_is_kept)
                    .into(),
                ],
            )],
        ]),
        Item::group(
            key!("settings-file-group-no-filter-save"),
            vec![Item::Row(vec![
                Control::check(
                    "no_filter_save_new",
                    key!("settings-file-no-filter-save-new"),
                    "bNoFilterSaveNew",
                    true,
                )
                .into(),
                Control::check(
                    "no_filter_save_file",
                    key!("settings-file-no-filter-save-file"),
                    "bNoFilterSaveFile",
                    true,
                )
                .into(),
            ])],
        ),
        Item::group(
            key!("settings-file-group-open"),
            vec![
                Item::Row(vec![
                    Control::check(
                        "drop_file_and_close",
                        key!("settings-file-drop-file-and-close"),
                        "bDropFileAndClose",
                        false,
                    )
                    .into(),
                    Item::label(key!("settings-file-drop-file-and-close-note")),
                ]),
                Item::Row(vec![
                    Control::number(
                        "drop_file_num_max",
                        key!("settings-file-drop-file-num-max-before"),
                        "nDropFileNumMax",
                        8,
                        1,
                        99,
                    )
                    .spin()
                    .when(drop_opens_many)
                    .into(),
                    Item::label(key!("settings-file-drop-file-num-max-after")),
                ]),
                Control::check(
                    "restore_cur_position",
                    key!("settings-file-restore-cur-position"),
                    "m_bRestoreCurPosition",
                    true,
                )
                .into(),
                Control::check(
                    "restore_bookmarks",
                    key!("settings-file-restore-bookmarks"),
                    "m_bRestoreBookmarks",
                    true,
                )
                .into(),
                Control::check(
                    "auto_mime_decode",
                    key!("settings-file-auto-mime-decode"),
                    "bAutoMIMEdecode",
                    false,
                )
                .into(),
                Control::check(
                    "query_if_code_change",
                    key!("settings-file-query-if-code-change"),
                    "bQueryIfCodeChange",
                    true,
                )
                .into(),
                Control::check(
                    "alert_if_file_not_exist",
                    key!("settings-file-alert-if-file-not-exist"),
                    "bAlertIfFileNotExist",
                    false,
                )
                .into(),
                Item::Row(vec![
                    Control::check(
                        "alert_if_large_file",
                        key!("settings-file-alert-if-large-file"),
                        "bAlertIfLargeFile",
                        false,
                    )
                    .into(),
                    Control::number(
                        "alert_file_size",
                        Label::Empty,
                        "nAlertFileSize",
                        10,
                        1,
                        2048,
                    )
                    .spin()
                    .named(key!("settings-file-alert-file-size-name"))
                    .when(large_file_is_warned)
                    .into(),
                    Item::label(key!("settings-file-alert-file-size-after")),
                ]),
                // Not Sakura's (ADR-0020, chapter 7): the name of the key is a proposal.
                Item::Row(vec![
                    Control::number(
                        "huge_file_size_mb",
                        Label::Empty,
                        "nHugeFileSizeMB",
                        crate::file_ops::prefs::HUGE_FILE_SIZE_MB_DEFAULT,
                        1,
                        1_000_000,
                    )
                    .named(key!("settings-file-huge-file-size-mb-name"))
                    .into(),
                    Item::label(key!("settings-file-huge-file-size-mb-after")),
                ]),
            ],
        ),
    ]
}

/// What OK does to the windows: the history's options, and the save of an unmodified document.
pub(in crate::common_settings) fn apply(env: &mut Env, after: &Values, before: Option<&Values>) {
    crate::history::set_options(
        env.cx,
        HistoryOptions {
            restore_cur_position: after.bool("restore_cur_position"),
            restore_bookmarks: after.bool("restore_bookmarks"),
            query_if_code_change: after.bool("query_if_code_change"),
        },
    );
    env.cx.set_global(FilePrefs {
        enable_unmodified_overwrite: after.bool("enable_unmodified_overwrite"),
        file_share_mode: after.int("file_share_mode"),
        check_file_time_stamp: after.bool("check_file_time_stamp"),
        autoload_delay: after.int("autoload_delay"),
        uneditable_if_unwritable: after.bool("uneditable_if_unwritable"),
        alert_if_file_not_exist: after.bool("alert_if_file_not_exist"),
        alert_if_large_file: after.bool("alert_if_large_file"),
        alert_file_size: after.int("alert_file_size"),
        auto_save: after.bool("auto_save"),
        auto_save_interval: after.int("auto_save_interval"),
        no_filter_save_new: after.bool("no_filter_save_new"),
        no_filter_save_file: after.bool("no_filter_save_file"),
        auto_mime_decode: after.bool("auto_mime_decode"),
        huge_file_size_mb: after.int("huge_file_size_mb"),
        huge_scan: crate::file_ops::prefs::prefs(env.cx).huge_scan,
    });
    // The copies of unsaved documents (ADR-0022). The size limit is not in the dialog: it stays as it was.
    let old = crate::unsaved::prefs::prefs(env.cx);
    env.cx.set_global(crate::unsaved::prefs::KeepPrefs {
        keep: after.bool("keep_unsaved"),
        no_ask: after.bool("keep_unsaved_no_ask"),
        max_mb: old.max_mb,
    });
    if before.is_some_and(|b| b.bool("keep_unsaved")) && !after.bool("keep_unsaved") {
        crate::unsaved::ask_to_clear(env.cx);
    }
    // The open documents take the new mode (`CEditDoc::OnChangeSetting`).
    crate::file_ops::lock::apply_setting(env.cx, after.int("file_share_mode"));
}

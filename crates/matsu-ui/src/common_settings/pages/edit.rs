//! 「編集」: `IDD_PROP_EDIT` (`sakura_core/sakura_rc.rc`), `CPropEdit`
//! (`sakura_core/prop/CPropComEdit.cpp`).
//!
//! Live: copy without a selection, paste of a row at the start of the row, the conversion of line
//! endings in a paste, the copy of wrapped rows with a line ending, the deselection after a copy,
//! the options of the overwrite mode, drag and drop inside the window, selecting a URL by a click,
//! and where the file dialogs start (`eOpenDialogDir`, `szOpenDialogSelDir`, read by
//! `crate::file_dialog`), the lock of the box selection and, from the settings file only, the paste of
//! a box copy as a box (`bAutoColmnPaste`). Not available: the Vista style
//! dialog: MATSU asks GPUI for the dialogs, which on Windows are always the Vista style (the
//! `IFileOpenDialog` in gpui-pre-windows 0.3.8, `platform.rs`), so the old style that the box
//! would switch to does not exist.

use gpui::{Context, Window};
use matsu_commands::edit_options;
use matsu_i18n::{key, tr};

use super::super::Env;
use super::super::dialog::CommonSettingsDialog;
use super::super::label::Label;
use super::super::model::{Control, Item, Values};

/// `OPENDIALOGDIR_CUR`, `OPENDIALOGDIR_MRU`, `OPENDIALOGDIR_SEL` (`eOpenDialogDir`).
const DIR_CURRENT: i32 = 0;
const DIR_RECENT: i32 = 1;
const DIR_SELECTED: i32 = 2;

fn drag_drop_is_on(values: &Values) -> bool {
    values.bool("use_ole_drag_drop")
}

/// `EnableEditPropInput`: the given folder is edited only when it is the one that is chosen.
fn given_folder_is_chosen(values: &Values) -> bool {
    values.int("open_dialog_dir") == DIR_SELECTED
}

pub(in crate::common_settings) fn items() -> Vec<Item> {
    vec![Item::Columns(vec![
        vec![
            Item::group(
                key!("settings-edit-group-copy"),
                vec![
                    Control::check(
                        "add_crlf_when_copy",
                        key!("settings-edit-add-crlf-when-copy"),
                        "bAddCRLFWhenCopy",
                        false,
                    )
                    .into(),
                    Control::check(
                        "copy_and_disable_selection",
                        key!("settings-edit-copy-and-disable-selection"),
                        "bCopyAndDisablSelection",
                        false,
                    )
                    .into(),
                    Control::check(
                        "enable_no_select_copy",
                        key!("settings-edit-enable-no-select-copy"),
                        "bEnableNoSelectCopy",
                        true,
                    )
                    .into(),
                    Control::check(
                        "enable_line_mode_paste",
                        key!("settings-edit-enable-line-mode-paste"),
                        "bEnableLineModePaste",
                        true,
                    )
                    .into(),
                    Control::check(
                        "convert_eol_paste",
                        key!("settings-edit-convert-eol-paste"),
                        "bConvertEOLPaste",
                        false,
                    )
                    .into(),
                ],
            ),
            Item::group(
                key!("settings-edit-group-drag-drop"),
                vec![
                    Control::check(
                        "use_ole_drag_drop",
                        key!("settings-edit-use-ole-drag-drop"),
                        "bUseOLE_DragDrop",
                        true,
                    )
                    .into(),
                    Control::check(
                        "use_ole_drop_source",
                        key!("settings-edit-use-ole-drop-source"),
                        "bUseOLE_DropSource",
                        true,
                    )
                    .when(drag_drop_is_on)
                    .into(),
                ],
            ),
            Item::group(
                key!("settings-edit-group-overwrite"),
                vec![
                    Control::check(
                        "not_overwrite_crlf",
                        key!("settings-edit-not-overwrite-crlf"),
                        "bNotOverWriteCRLF",
                        true,
                    )
                    .into(),
                    Control::check(
                        "overwrite_fix_mode",
                        key!("settings-edit-overwrite-fix-mode"),
                        "bOverWriteFixMode",
                        false,
                    )
                    .into(),
                    Control::check(
                        "overwrite_box_delete",
                        key!("settings-edit-overwrite-box-delete"),
                        "bOverWriteBoxDelete",
                        false,
                    )
                    .into(),
                ],
            ),
        ],
        vec![
            Item::group(
                key!("settings-edit-group-clickable-url"),
                vec![
                    Control::check(
                        "select_clicked_url",
                        key!("settings-edit-select-clicked-url"),
                        "bSelectClickedURL",
                        true,
                    )
                    .into(),
                ],
            ),
            Item::group(
                key!("settings-edit-group-open-dialog-dir"),
                vec![
                    Control::radio(
                        "open_dialog_dir",
                        key!("settings-edit-open-dialog-dir-current"),
                        "eOpenDialogDir",
                        DIR_CURRENT,
                        DIR_CURRENT,
                    )
                    .into(),
                    Control::radio(
                        "open_dialog_dir",
                        key!("settings-edit-open-dialog-dir-recent"),
                        "eOpenDialogDir",
                        DIR_RECENT,
                        DIR_CURRENT,
                    )
                    .into(),
                    Control::radio(
                        "open_dialog_dir",
                        key!("settings-edit-open-dialog-dir-selected"),
                        "eOpenDialogDir",
                        DIR_SELECTED,
                        DIR_CURRENT,
                    )
                    .into(),
                    Item::Row(vec![
                        Control::text(
                            "open_dialog_sel_dir",
                            Label::Empty,
                            "szOpenDialogSelDir",
                            matsu_config::dialog_dir::DEFAULT_SELECTED,
                        )
                        .named(key!("settings-edit-open-dialog-sel-dir-name"))
                        .when(given_folder_is_chosen)
                        .into(),
                        Control::button(
                            "open_dialog_sel_dir_browse",
                            key!("settings-edit-open-dialog-sel-dir-browse"),
                            browse,
                        )
                        .named(key!("settings-edit-open-dialog-sel-dir-browse-name"))
                        .when(given_folder_is_chosen)
                        .into(),
                    ]),
                ],
            ),
            Control::check(
                "vista_style_file_dialog",
                key!("settings-edit-vista-style-file-dialog"),
                "bVistaStyleFileDialog",
                true,
            )
            .unavailable()
            .into(),
            Item::group(
                key!("settings-edit-group-other"),
                vec![
                    Control::check(
                        "enable_ext_eol",
                        key!("settings-edit-enable-ext-eol"),
                        "bEnableExtEol",
                        false,
                    )
                    .into(),
                    Control::check(
                        "box_select_lock",
                        key!("settings-edit-box-select-lock"),
                        "bBoxSelectLock",
                        true,
                    )
                    .into(),
                ],
            ),
            // Sakura has no control for it, only the key in the settings file (`bAutoColmnPaste`,
            // `CShareData_IO.cpp`; not in `IDD_PROP_EDIT`). The dialog keeps the value and
            // writes it back, and the paste reads it: the text of a box copy is always pasted as a box.
            Item::Hidden(vec![Control::check(
                "auto_column_paste",
                Label::Empty,
                "bAutoColmnPaste",
                true,
            )]),
        ],
    ])]
}

/// `IDC_BUTTON_FILEOPENDIR`: chooses the given folder. The box starts the dialog (its meta
/// folders expanded) and takes the folder back with `%` doubled (`STR_PROPEDIT_SELECT_DIR`).
fn browse(
    dialog: &mut CommonSettingsDialog,
    window: &mut Window,
    cx: &mut Context<CommonSettingsDialog>,
) {
    dialog.choose_folder(
        "open_dialog_sel_dir",
        tr!("settings-edit-open-dialog-sel-dir-title"),
        window,
        cx,
    );
}

/// What OK does to the windows: the options of the commands. The start folder of the dialogs is
/// read from the settings each time a dialog opens.
pub(in crate::common_settings) fn apply(_env: &mut Env, after: &Values, _before: Option<&Values>) {
    let mut options = edit_options::get();
    options.enable_no_select_copy = after.bool("enable_no_select_copy");
    options.enable_line_mode_paste = after.bool("enable_line_mode_paste");
    options.convert_eol_paste = after.bool("convert_eol_paste");
    // Open documents read it on their next edit (`SharedDocument::parts_mut`), as Sakura reads it
    // where it makes a line; the lines that exist are not split again.
    options.ext_eol = after.bool("enable_ext_eol");
    // The mouse reads them at each press (`view/mouse.rs`).
    options.drag_drop = after.bool("use_ole_drag_drop");
    options.drop_source = after.bool("use_ole_drop_source");
    options.select_clicked_url = after.bool("select_clicked_url");
    options.add_crlf_when_copy = after.bool("add_crlf_when_copy");
    options.copy_and_disable_selection = after.bool("copy_and_disable_selection");
    options.not_overwrite_crlf = after.bool("not_overwrite_crlf");
    options.overwrite_fix_mode = after.bool("overwrite_fix_mode");
    options.overwrite_box_delete = after.bool("overwrite_box_delete");
    // The box moves read it when they begin a box (`CommandContext::ensure_box`).
    options.box_select_lock = after.bool("box_select_lock");
    // Paste reads it (`CommandContext::paste`); the key has no control (`bAutoColmnPaste`).
    options.auto_column_paste = after.bool("auto_column_paste");
    edit_options::set(options);
}

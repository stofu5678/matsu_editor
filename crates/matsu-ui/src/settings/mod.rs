//! MATSU Editor's settings file (`matsu.ini`, in the format of Sakura's `sakura.ini`) in the window (ADR-0010).
//!
//! [`UserSettings`] is the file read through `matsu-config`; [`ViewSettings`] is what the editor
//! view takes from it for one file. Both are plain data, so they are tested without a window.
//!
//! * [`view_settings`]: font, tab width, wrap, what is shown, colors: the meaning of Sakura's keys.
//! * [`mac_key_layout`]: `[MATSU]` `nMacKeyLayout`, how the key table is read on macOS.
//! * [`doc_type`]: which document type a file name has.
//! * [`zoom`]: the steps of the font size (`F_SETFONTSIZEUP` / `F_SETFONTSIZEDOWN`).
//!
//! # Items that Sakura does not have
//!
//! They go in the section `[MATSU]`, which Sakura does not use, so that Sakura can still open the
//! file (ADR-0010). Now: `nMacKeyLayout` (0 standard, 1 all Control, 2 Cmd as Ctrl; macOS only).
//!
//! # Where the file is
//!
//! `matsu_config::location` says where to look on each OS; the final place is still open (ADR-0010,
//! #31). A file that is not there is not an error: every value is Sakura's default.
//!
//! # Writing it back
//!
//! The window writes only the section `[MRU]` (the recent files and folders, `crate::history`) and
//! the tab keys of `[Common]` (`bDispTabWnd`, `bDispTabWndMultiWin`, `crate::tabs::settings`), at
//! once and safely for several windows; the rest of the file stays as it was.
//!
//! The window does not write the other sections. Sakura writes it when the last window closes, but the values
//! this PR changes at run time (the font size by Ctrl+wheel, the wrap method, the status bar of
//! this window) are Sakura's *temporary* settings: `F_SETFONTSIZEUP` and `F_SETFONTSIZEDOWN` run
//! `Command_SETFONTSIZE` in mode 2 ("一時適用フォント"), the `F_TMPWRAP*` functions say
//! "(一時設定)", and `Command_WRAPWINDOWWIDTH` does not touch the common settings
//! (`sakura_core/cmd/CViewCommander_Settings.cpp`). Only `F_SHOWSTATUSBAR` changes a common
//! setting (`bDispSTATUSBAR`); the menu command keeps it for the session, and
//! only 共通設定's OK writes it to the file (`crate::common_settings`).

pub mod doc_type;
pub mod mac_key_layout;
pub mod new_document;
pub mod view_settings;
pub mod zoom;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use matsu_commands::keymap::user::parse_entries;
use matsu_commands::keymap::{KeyMap, Platform, UserRow};
use matsu_config::Profile;
use matsu_config::ini_store::IniStore;
use matsu_config::location::{Environment, Os, candidate_paths, find_existing};
use matsu_config::settings::DocumentTypes;
use matsu_config::{migrate_old_name, portable_copy};

pub use mac_key_layout::MacKeyLayout;
pub use new_document::NewDocumentDefaults;
pub use view_settings::{Colors, DiffColor, Marks, ViewSettings, WrapMethod};

/// The settings file, read once at startup. This is the start-up copy of the content: it is made
/// again only by the writers that rebuild it (the dialogs that write the file), and what other
/// writers changed since is not in it. The live content is `IniStore::read` of the session's
/// store (`settings::ini_store`).
#[derive(Clone, Debug, Default)]
pub struct UserSettings {
    /// Where writers put the file: the path of the session's store (`IniStore::path`), the one
    /// source of it, even when the file is not there yet. `None` without a store; then
    /// [`history_file`] asks `matsu-config` for the place.
    destination: Option<PathBuf>,
    profile: Option<Profile>,
    /// The document types: Sakura's built-in ones with what the file overrides and adds.
    types: Arc<DocumentTypes>,
    /// The registered one-liners (`[OneLiner]`), read once with the profile: the menus and the toolbar ask for them
    /// every time they are drawn.
    oneliners: Arc<matsu_config::settings::oneliner::OneLiners>,
    /// The destinations of sending to a generative AI (`[AI]`, ADR-0035), read with the profile for the same reason.
    ai: Arc<matsu_config::settings::ai::AiDestinations>,
    path: Option<PathBuf>,
    /// Things in the file that could not be used, for the status bar.
    pub warnings: Vec<String>,
}

impl gpui::Global for UserSettings {}

/// The defaults of a new document for a file called `file_name`, from the settings file the
/// application read at startup (Sakura's, with the line ending of the OS, without one).
pub fn new_document_defaults(cx: &gpui::App, file_name: Option<&str>) -> NewDocumentDefaults {
    let mut defaults = cx
        .try_global::<UserSettings>()
        .map(|user| user.new_document_defaults(file_name))
        .unwrap_or_default();
    // 「MIMEエンコードされたヘッダをデコードする」 is a common setting, not a type's
    defaults.mime_decode = crate::file_ops::prefs::prefs(cx).auto_mime_decode;
    defaults
}

/// [`new_document_defaults`] for the document type that `-TYPE=ext` chose (the extension
/// decides, as `CDocTypeManager::GetDocumentTypeOfExt`).
pub fn new_document_defaults_for_ext(cx: &gpui::App, ext: &str) -> NewDocumentDefaults {
    let mut defaults = crate::doc_types::with_user(cx, |user| {
        let index = user.document_types().type_index_for_ext(ext);
        user.new_document_defaults_of_type(index)
    });
    defaults.mime_decode = crate::file_ops::prefs::prefs(cx).auto_mime_decode;
    defaults
}

/// [`new_document_defaults`] for the document type with this ID (the `.nType` that the history
/// wrote, `CDocTypeManager::GetDocumentTypeOfId`). `None` when no type has the ID any more.
pub fn new_document_defaults_for_id(cx: &gpui::App, id: i32) -> Option<NewDocumentDefaults> {
    let mut defaults = crate::doc_types::with_user(cx, |user| {
        let index = user.document_types().iter().position(|t| t.id == id)?;
        Some(user.new_document_defaults_of_type(index))
    })?;
    defaults.mime_decode = crate::file_ops::prefs::prefs(cx).auto_mime_decode;
    Some(defaults)
}

/// The message of the migration from the old settings, with the time it was made.
///
/// Kept for the thread that starts the application, which is the one that draws the windows; so the tests,
/// each on a thread of its own, do not see the message of another.
mod startup_slot {
    use std::cell::RefCell;
    use std::time::Instant;

    thread_local! {
        pub(super) static SLOT: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
    }
}

/// How long the message of the migration stays in the status bar.
const STARTUP_NOTICE_TIME: std::time::Duration = std::time::Duration::from_secs(20);

/// Copies the settings of the old name to the places of `matsu.ini` when they are missing there
/// (`matsu_config::migrate_old_name`; ADR-0021). Call it once at the start, after `-PROF=`, before the
/// settings file is read. The language of the program comes from that file, so what happened is told later, with
/// [`OldSettings::tell`]. TEMPORARY: delete at version 1.0.
pub(crate) fn migrate_old_settings() -> OldSettings {
    // With `MultiUser=1` next to the program: the `matsu.ini` there goes to the per-user place first
    // (`matsu_config::portable_copy`), so that it counts as a current file for the migration below.
    let copied = portable_copy::copy_to_user_place(Os::current(), &Environment::from_process());
    let migrated = migrate_old_name::migrate(Os::current(), &Environment::from_process());
    OldSettings { copied, migrated }
}

/// What [`migrate_old_settings`] did.
pub(crate) struct OldSettings {
    copied: portable_copy::Outcome,
    migrated: migrate_old_name::Outcome,
}

impl OldSettings {
    /// Whether there is a settings file of the user that could not be copied to the place of `matsu.ini`. The next start
    /// tries it again, as long as there is no `matsu.ini`.
    pub(crate) fn left_behind(&self) -> bool {
        matches!(self.copied, portable_copy::Outcome::Failed { .. })
            || matches!(self.migrated, migrate_old_name::Outcome::Failed { .. })
    }

    /// Tells the user, in the language of the program.
    pub(crate) fn tell(&self) {
        for notice in [self.copied.notice(), self.migrated.notice()]
            .into_iter()
            .flatten()
        {
            tell_at_start(&notice);
        }
    }
}

/// Tells the user of something that the start did: on the standard error, and with [`set_startup_notice`].
pub(crate) fn tell_at_start(notice: &str) {
    eprintln!("matsu: {notice}");
    set_startup_notice(notice);
}

/// Keeps the message of a migration for [`startup_notice`]. A message that is there already (another migration at
/// the same start) stays, and this one follows it.
pub(crate) fn set_startup_notice(text: &str) {
    startup_slot::SLOT.with(|slot| {
        let mut slot = slot.borrow_mut();
        let text = match slot.take() {
            Some((before, _)) => format!("{before} {text}"),
            None => text.to_owned(),
        };
        *slot = Some((text, std::time::Instant::now()));
    });
}

/// The message of the migration, for a while after the start: the status bar of every window shows it where
/// the notice goes, while there is no other notice. (It is not kept in a window: the windows of a first start
/// load a file or reset their notice, and a window can be replaced.)
pub(crate) fn startup_notice() -> Option<String> {
    startup_slot::SLOT.with(|slot| {
        slot.borrow()
            .as_ref()
            .filter(|(_, since)| since.elapsed() < STARTUP_NOTICE_TIME)
            .map(|(text, _)| text.clone())
    })
}

/// How long the message of the migration still has to stay, `None` when there is none (or it is
/// over). A window starts a timer of this length that repaints it, so the message goes at its
/// time and not at the next repaint of whatever reason.
pub(crate) fn startup_notice_left() -> Option<std::time::Duration> {
    startup_slot::SLOT.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|(_, since)| STARTUP_NOTICE_TIME.checked_sub(since.elapsed()))
    })
}

/// Drops the message of the migration: its time is over (the timer of a window ran out).
pub(crate) fn expire_startup_notice() {
    startup_slot::SLOT.with(|slot| *slot.borrow_mut() = None);
}

/// The settings file as the start of the program finds it.
pub(crate) struct SettingsFile {
    /// The path of the session's store, if there is one.
    destination: Option<PathBuf>,
    content: FileContent,
}

/// What is in the place of the settings file.
#[derive(Debug)]
pub(crate) enum FileContent {
    /// No file: this is the first start.
    Missing,
    Read {
        path: PathBuf,
        profile: Profile,
    },
    /// There is a file, but it could not be read.
    Unreadable {
        path: PathBuf,
        error: std::io::Error,
    },
}

impl SettingsFile {
    /// Reads the file from where `matsu-config` looks for it on this OS, through `store` (the one
    /// read of the session: with writing off it is the session's copy, not the disk). Without a
    /// store (no place for the file) there is nothing to read.
    pub(crate) fn read(store: Option<&IniStore>) -> Self {
        Self::read_through(
            &candidate_paths(Os::current(), &Environment::from_process()),
            store,
        )
    }

    fn read_through(candidates: &[PathBuf], store: Option<&IniStore>) -> Self {
        let destination = store.map(|store| store.path().to_owned());
        let Some(found) = find_existing(candidates) else {
            return Self {
                destination,
                content: FileContent::Missing,
            };
        };
        // The path is the store's when there is one (it is the file that `find_existing` found).
        let path = destination.clone().unwrap_or_else(|| found.to_owned());
        let read = match store {
            Some(store) => store.read(),
            None => Profile::load(&path),
        };
        let content = match read {
            Ok(profile) => FileContent::Read { path, profile },
            Err(error) => FileContent::Unreadable { path, error },
        };
        Self {
            destination,
            content,
        }
    }

    pub(crate) fn content(&self) -> &FileContent {
        &self.content
    }
}

impl UserSettings {
    /// No file: Sakura's defaults.
    pub fn none() -> Self {
        Self::default()
    }

    /// Reads the first of `candidates` that is a file.
    pub fn load_from(candidates: &[PathBuf]) -> Self {
        Self::from_file(SettingsFile::read_through(candidates, None))
    }

    /// The settings of the file that the start read. The names of the document types are made here, so the language
    /// of the program is chosen before.
    pub(crate) fn from_file(file: SettingsFile) -> Self {
        let destination = file.destination;
        match file.content {
            FileContent::Missing => Self {
                destination,
                ..Self::none()
            },
            FileContent::Read { path, profile } => Self::from_profile(profile, Some(path)),
            FileContent::Unreadable { path, error } => Self {
                warnings: vec![format!("{}: {error}", path.display())],
                path: Some(path),
                destination,
                ..Self::none()
            },
        }
    }

    /// Settings from a profile that is already read.
    pub fn from_profile(profile: Profile, path: Option<PathBuf>) -> Self {
        let (_, problems) = parse_entries(profile.entries("KeyBind"));
        let warnings = problems.iter().map(ToString::to_string).collect();
        Self {
            types: Arc::new(DocumentTypes::from_profile(&profile)),
            oneliners: Arc::new(matsu_config::settings::oneliner::OneLiners::from_profile(
                &profile,
            )),
            ai: Arc::new(matsu_config::settings::ai::AiDestinations::from_profile(
                &profile,
            )),
            profile: Some(profile),
            destination: path.clone(),
            path,
            warnings,
        }
    }

    /// The file this was read from.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The file as read, for the settings the window itself looks at.
    pub fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    /// Where the file dialogs start (「ファイルダイアログの初期位置」, `eOpenDialogDir`).
    pub fn dialog_dir(&self) -> matsu_config::dialog_dir::DialogDirSetting {
        self.profile
            .as_ref()
            .map(matsu_config::dialog_dir::DialogDirSetting::from_profile)
            .unwrap_or_default()
    }

    /// `[Folders]` `szMACROFOLDER`, the folder of the macros (マクロ用フォルダー), as written. `None`
    /// when the file does not have it.
    pub fn macro_folder(&self) -> Option<String> {
        matsu_config::settings::macros::macro_folder(self.profile.as_ref()?)
    }

    /// The registered macros (登録マクロ, `[Macro]`) and the three automatic ones.
    pub fn registered_macros(&self) -> matsu_config::settings::macros::RegisteredMacros {
        self.profile
            .as_ref()
            .map(matsu_config::settings::macros::RegisteredMacros::from_profile)
            .unwrap_or_default()
    }

    /// The registered one-liners (ワンライナー, `[OneLiner]`, ADR-0029) and the history of the input dialog.
    pub fn oneliners(&self) -> matsu_config::settings::oneliner::OneLiners {
        (*self.oneliners).clone()
    }

    /// The registered one-liners, to keep beyond the borrow of the settings.
    pub fn shared_oneliners(&self) -> Arc<matsu_config::settings::oneliner::OneLiners> {
        Arc::clone(&self.oneliners)
    }

    /// Makes `table` the registered one-liners of these settings, and of the profile they keep, without reading the
    /// rest of the file again (the history of the input dialog changes at every run).
    pub(crate) fn set_oneliners(&mut self, table: matsu_config::settings::oneliner::OneLiners) {
        let profile = self.profile.get_or_insert_with(Profile::new);
        // The values were checked when `table` was written to the file; one the profile cannot hold stays as it was.
        let _ = table.store(profile);
        self.oneliners = Arc::new(table);
    }

    /// The destinations of sending to a generative AI (`[AI]`, ADR-0035).
    /// A shared handle: no copy of the 50 destinations.
    pub fn shared_ai_destinations(&self) -> Arc<matsu_config::settings::ai::AiDestinations> {
        Arc::clone(&self.ai)
    }

    /// Makes `table` the destinations of these settings, and of the profile they keep, without reading the rest of
    /// the file again (「次から聞かない」 changes one destination).
    pub(crate) fn set_ai_destinations(
        &mut self,
        table: matsu_config::settings::ai::AiDestinations,
    ) {
        let profile = self.profile.get_or_insert_with(Profile::new);
        // The values were checked when `table` was written to the file; one the profile cannot hold stays as it was.
        let _ = table.store(profile);
        self.ai = Arc::new(table);
    }

    /// The document types (タイプ別設定).
    pub fn document_types(&self) -> &DocumentTypes {
        &self.types
    }

    /// The document types, to keep beyond the borrow of the settings.
    pub fn shared_types(&self) -> Arc<DocumentTypes> {
        Arc::clone(&self.types)
    }

    /// The index of the document type of a file called `file_name` (no folder), or of a new
    /// document (the basic type).
    pub fn type_index_for(&self, file_name: Option<&str>) -> usize {
        file_name.map_or(0, |name| self.types.type_index_for_file_name(name))
    }

    /// The settings of the view for a file called `file_name` (no folder), or for a new document.
    pub fn view_settings(&self, file_name: Option<&str>) -> ViewSettings {
        self.view_settings_of_type(self.type_index_for(file_name))
    }

    /// The settings of the view for document type `index`.
    pub fn view_settings_of_type(&self, index: usize) -> ViewSettings {
        let empty;
        let profile = match &self.profile {
            Some(profile) => profile,
            None => {
                empty = Profile::new();
                &empty
            }
        };
        let mut settings = ViewSettings::from_types(&self.types, index, profile, Os::current());
        // `CEditDoc::SetBackgroundImage`: a relative path is under the folder of the settings
        // file, or else under the folder of the program (`GetInidirOrExedir`).
        if let Some(image) = settings.back_image.take() {
            let ini_dir = self.path.as_deref().and_then(Path::parent);
            settings.back_image =
                Some(image.resolved(ini_dir, crate::support::help::exe_dir().as_deref()));
        }
        settings
    }

    /// The key map for `platform`: Sakura's table read the way `[MATSU]` `nMacKeyLayout` says
    /// (macOS only), with the user's `[KeyBind]` rows over it.
    pub fn key_map(&self, platform: Platform) -> KeyMap {
        let layout = self
            .profile
            .as_ref()
            .map_or_else(MacKeyLayout::default, MacKeyLayout::from_profile);
        let mut map = KeyMap::new(layout.options(platform));
        map.apply_user_rows(&self.key_rows());
        map
    }

    /// The encoding, BOM and line ending of a new document, or of a file that has no line ending,
    /// for a file called `file_name` (`None` for an untitled document). See [`new_document`].
    pub fn new_document_defaults(&self, file_name: Option<&str>) -> NewDocumentDefaults {
        match &self.profile {
            Some(profile) => NewDocumentDefaults::from_types(profile, &self.types, file_name),
            None => NewDocumentDefaults::default(),
        }
    }

    /// What a Grep needs to detect the encoding of each file with the settings of its type
    /// ([`GrepInfo::type_detect`](crate::grep::engine::GrepInfo::type_detect)); `None` without a
    /// settings file.
    pub fn grep_type_detect(&self) -> Option<crate::grep::engine::TypeDetect> {
        let profile = self.profile.as_ref()?;
        Some(crate::grep::engine::TypeDetect::new(
            self.shared_types(),
            profile.clone(),
        ))
    }

    /// The encoding, BOM and line ending a document of type `index` gets.
    pub fn new_document_defaults_of_type(&self, index: usize) -> NewDocumentDefaults {
        match &self.profile {
            Some(profile) => NewDocumentDefaults::for_type(profile, index),
            None => NewDocumentDefaults::default(),
        }
    }

    /// The custom menus and the right-click menu (`[CustMenu]`): Sakura's defaults under what the file sets.
    pub fn custom_menus(&self) -> matsu_config::settings::CustomMenus {
        match &self.profile {
            Some(profile) => {
                matsu_config::settings::CustomMenus::from_profile(profile, &function_code_of_name)
            }
            None => matsu_config::settings::CustomMenus::default(),
        }
    }

    /// The main menu (`[MainMenu]`): Sakura's default (`MainMenu.ini`) when the file has no menu, with the
    /// items that newer versions added to a menu an older version wrote.
    pub fn main_menu(&self) -> matsu_config::settings::MainMenu {
        match &self.profile {
            Some(profile) => matsu_config::settings::MainMenu::from_profile(
                profile,
                &function_code_of_name,
                crate::menu::default_main_menu(),
            ),
            None => crate::menu::default_main_menu().clone(),
        }
    }

    /// 「アクセスキーを必ず( )付で表示」 (`bKeyParentheses`): the setting `MakeMenuLabel` reads for every
    /// menu Sakura builds with access keys, not for the main menu only.
    pub fn key_parentheses(&self) -> bool {
        self.main_menu().key_parentheses
    }

    /// The user's key bindings (`[KeyBind]`), to put over Sakura's table. Empty without a file.
    pub fn key_rows(&self) -> Vec<UserRow> {
        match &self.profile {
            Some(profile) => parse_entries(profile.entries("KeyBind")).0,
            None => Vec::new(),
        }
    }
}

/// `GetFunctionStrToFunctionCode`: the function a name in a menu stands for: a plugin command that is
/// loaded when the name has a `/` (`GetPlugCmdInfoByName`), else a macro name.
pub fn function_code_of_name(name: &str) -> Option<u16> {
    if name.contains('/') {
        return matsu_commands::plugin_commands::by_name(name);
    }
    matsu_commands::macro_names::by_name(name).map(|f| f.code)
}

/// The store of the settings file of this session, made once at the start (`launch`): at the place
/// where writers put the file, even when it does not exist yet, so that the first run saves
/// (`history_file`). `None` if the OS has no such place; then nothing is saved and nothing is read.
pub(crate) fn open_store() -> Option<IniStore> {
    matsu_config::location::settings_file(Os::current(), &Environment::from_process())
        .map(open_store_at)
}

/// The store of the settings file at `path`. `[Other]` `bIniReadOnly` in the file decides, from the one
/// read that opens the store, whether the session writes anything (`IniStore::open_as_file_says`).
pub(crate) fn open_store_at(path: PathBuf) -> IniStore {
    IniStore::open_as_file_says(path)
}

#[cfg(test)]
mod ini_session_tests;
#[cfg(test)]
pub(crate) mod off_check;

/// A store of the settings file at `path` with writing on, for the tests.
#[cfg(test)]
pub(crate) fn test_store(path: impl Into<PathBuf>) -> IniStore {
    IniStore::open(path, matsu_config::ini_store::Writing::On)
}

/// The store the tests of the windows give the history: at the file `user` was read from, as
/// `launch` does (and, as it does, at the place for a new file when there is none).
#[cfg(test)]
pub(crate) fn install_test_store(cx: &mut gpui::App, user: &UserSettings) {
    install_store(cx, history_file(user).map(test_store));
}

/// The owner of the session's store: one app-wide `Global`, set once at the start (`app::run`)
/// before the history and the preferences are made. Everything that reads or writes `matsu.ini`
/// reaches the store through it (a handle is a clone of the same `Arc`, not another store).
/// `None` inside: there is no place for the file, in this run or in this test.
struct SessionStore(Option<IniStore>);

impl gpui::Global for SessionStore {}

/// Makes `store` the store of this session.
pub(crate) fn install_store(cx: &mut gpui::App, store: Option<IniStore>) {
    cx.set_global(SessionStore(store));
}

/// The store of the settings file of this session, if there is a place for the file.
pub(crate) fn ini_store(cx: &gpui::App) -> Option<IniStore> {
    cx.try_global::<SessionStore>()?.0.clone()
}

/// The settings file the writers write to: the path of the session's store when `user` was made
/// with one, else the file that was read, or else the place where `matsu-config` writes a new one.
/// `None` if the OS has no such place.
pub fn history_file(user: &UserSettings) -> Option<PathBuf> {
    (user.destination.clone())
        .or_else(|| user.path().map(Path::to_owned))
        .or_else(|| {
            matsu_config::location::settings_file(Os::current(), &Environment::from_process())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bom(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(text.as_bytes());
        bytes
    }

    #[test]
    fn no_file_means_the_defaults() {
        let s = UserSettings::load_from(&[PathBuf::from("/no/such/dir/matsu.ini")]);
        assert!(s.path().is_none());
        assert!(s.warnings.is_empty());
        // A file of an unknown type, and a new document, are the basic type.
        assert_eq!(s.view_settings(Some("a.xyz")), ViewSettings::default());
        assert_eq!(s.view_settings(None), ViewSettings::default());
        // The built-in types are there without a file: .txt is テキスト.
        assert_eq!(s.view_settings(Some("a.txt")).type_index, 1);
        // Sakura's 17, MATSU Editor's own 10 (ADR-0017), and 3 copies of the basic type.
        assert_eq!(s.document_types().len(), 36);
        assert!(s.key_rows().is_empty());
    }

    #[test]
    fn the_first_existing_candidate_is_read() {
        let dir = std::env::temp_dir().join(format!("matsu-ui-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("matsu.ini");
        std::fs::write(
            &path,
            bom("[Types(0)]\r\nnInts=0,10240,0,2,-1,-1,0,1,1,0,0,0\r\n"),
        )
        .unwrap();
        let s = UserSettings::load_from(&[dir.join("missing.ini"), path.clone()]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(s.path(), Some(path.as_path()));
        assert_eq!(s.view_settings(None).tab_width, 2);
    }

    #[test]
    fn key_bindings_come_from_the_key_bind_section() {
        // `KeyBind[NNN]=KKKK,F0..F7,Name`: the key code in hex (0x41 is A), then the function of
        // each modifier combination; Ctrl+A (index 2) is 30020 (F_SELECTALL) in Sakura's table,
        // here it is F_UNDO (30210).
        let text = "[KeyBind]\r\nKeyBind[000]=0041,0,0,30210,0,0,0,0,0,A\r\nKeyBind[001]=zz,0\r\n";
        let s = UserSettings::from_profile(Profile::from_bytes(&bom(text)), None);
        let rows = s.key_rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].functions[2], 30210);
        // The broken row is reported, not fatal.
        assert_eq!(s.warnings.len(), 1);
        assert!(s.warnings[0].contains("KeyBind[001]"));
    }
}

//! OK: writes the settings file and brings the windows up to date.

use gpui::{AnyWindowHandle, App};
use matsu_config::settings::{convert_defaults, display_language};
use matsu_config::{Profile, ProfileError};

use super::model::{Control, Values};
use super::{Env, Page, pages};
use crate::settings::UserSettings;

/// Writes the values of the live controls to `[Common]` under the lock of the settings file (so
/// that the rest of the file, and what another window wrote meanwhile, stay), makes the settings
/// that the application reads from the file (the start folder of the file dialogs, the history)
/// the new ones, and lets every page apply its values to the windows.
///
/// Another language is written with the rest, and the defaults that the file has in the old language become those of the
/// new one (`CControlTray::DispatchEvent`, `ConvertLangValues`); then it is the one of the program. The file is
/// left without the key as long as nobody chose another language.
///
/// A file that cannot be written (no place for it, no right to write) leaves the settings for this
/// session, as the tab keys and the history do.
pub(super) fn commit(
    cx: &mut App,
    controls: &[Control],
    before: &Values,
    after: &Values,
    opener: Option<AnyWindowHandle>,
) {
    // A window that moved while the sheet was open keeps its new place in the file.
    let stored = super::pages::window::keep_current_geometry(cx, before, after);
    let old = matsu_i18n::language();
    let new = pages::window::chosen_language(after);
    let mut in_old_language = None;
    let mut store = |profile: &mut Profile| -> Result<bool, ProfileError> {
        let mut changed = stored.store(controls, profile)?;
        if new != old {
            in_old_language = Some(Values::load(controls, profile));
            convert_defaults(profile, old, new)?;
            display_language::store(profile, new)?;
            changed = true;
        }
        Ok(changed)
    };
    let mut written: Option<Profile> = None;
    crate::history::write_settings(cx, |profile| {
        let changed = store(profile)?;
        written = Some(profile.clone());
        Ok(changed)
    });
    let user = cx.try_global::<UserSettings>().cloned();
    let profile = written.unwrap_or_else(|| {
        let mut profile = user
            .as_ref()
            .and_then(|user| user.profile().cloned())
            .unwrap_or_default();
        // The values are valid, so this only fails for a key or value the file cannot hold.
        let _ = store(&mut profile);
        profile
    });
    if new != old {
        matsu_i18n::set_language(new);
    }
    // The pages take what the file has now, also where a key is not in it: that is the default of the language.
    let mut after = std::borrow::Cow::Borrowed(after);
    if let Some(in_old_language) = in_old_language {
        after
            .to_mut()
            .take_changes(&in_old_language, Values::load(controls, &profile));
    }
    let path = user.as_ref().and_then(crate::settings::history_file);
    cx.set_global(UserSettings::from_profile(profile, path));

    let mut env = Env { cx, opener };
    for page in Page::ALL {
        if page.items().is_some() {
            page.apply(&mut env, &after, Some(before));
        }
    }
    // What the user enabled may have changed the commands of the plugins, which the keys name.
    if crate::plugin_commands::refresh(env.cx) {
        pages::keys::rebuild_key_map(&mut env);
        // A toolbar button that names a command reads as an undefined one while its plugin is off.
        if let Some(user) = env.cx.try_global::<UserSettings>().cloned() {
            crate::bars::toolbar::install(env.cx, &user);
        }
    }
    // The menus read the settings (the history, the custom menus): make them again from the new ones.
    if new == old {
        crate::app::refresh_menus(env.cx);
    } else {
        crate::display_language::language_changed(env.cx, old);
    }
}

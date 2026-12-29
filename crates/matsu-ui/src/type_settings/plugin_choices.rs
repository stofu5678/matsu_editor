//! The smart indent choices that the plugins add to the list of the type settings (ADR-0026, chapter 1).
//!
//! Sakura adds the label of a plug to the list of its jack when the plugin is loaded
//! (`CJackManager::RegisterPlug`: `CPropTypesScreen::AddSIndentMethod` for `SmartIndent`) and stores
//! the function code of the plug as the value (`CPlug::GetSmartIndentType`). The lists are the
//! built-in choices, then the plugins' in the order the plugins were loaded.
//!
//! Here the choices are those of the plugins that can run now: plugins are switched on, the plugin is
//! in the table, supported, and the user agreed to its files as they are. They are made when the
//! sheet opens ([`forget_smart_indent_plugs`]) and kept while it is open: the page asks at every draw.
//! A value that no choice stands for (the plugin was switched off, removed or changed) is listed as
//! 「（使えないプラグイン N）」 by the page ([`list_unusable`]), and OK writes it back as
//! it is, so switching a plugin off for a while does not change the types that use it.

use std::cell::RefCell;

use gpui::App;
use matsu_commands::plugin_commands;
use matsu_config::plugins::consent::{Consent, ConsentFile};
use matsu_config::plugins::{DEFAULT_LANGUAGE, Jack, PluginSettings, PluginState};
use matsu_i18n::tr;

/// A plug of the `SmartIndent` jack. It holds what the label of the choice is made of and not the label, which is in
/// the language of the program and is made when the list is drawn ([`Plug::choice`]).
struct Plug {
    /// The label that the definition of the plugin gives the plug.
    label: String,
    /// Whether the plugin is resident, as it has to be for this jack.
    resident: bool,
    /// The function code.
    code: i32,
}

impl Plug {
    /// The choice of the list. One that does nothing, because its plugin is not resident, says so.
    fn choice(&self) -> (String, i32) {
        let label = if self.resident {
            self.label.clone()
        } else {
            tr!("types-plugin-not-resident", plugin = self.label.as_str())
        };
        (label, self.code)
    }
}

/// Adds the value `now` to the choices of a list when none of them has it (its plugin is off or gone), so that the
/// page shows it and OK keeps it.
pub(super) fn list_unusable(choices: &mut Vec<(String, i32)>, now: i32) {
    if !choices.iter().any(|(_, value)| *value == now) {
        choices.push((tr!("types-plugin-not-usable", number = now), now));
    }
}

thread_local! {
    /// The plugs made last. Making them reads the definitions and checks the files of the plugins.
    static PLUGS: RefCell<Option<Vec<Plug>>> = const { RefCell::new(None) };
}

/// Forgets the plugs made last: the next ask makes them again.
pub(crate) fn forget_smart_indent_plugs() {
    PLUGS.with(|plugs| *plugs.borrow_mut() = None);
}

/// The plugs of the `SmartIndent` jack of the plugins that can run, with their function codes.
pub(crate) fn smart_indent_plugs(cx: &App) -> Vec<(String, i32)> {
    PLUGS.with(|plugs| {
        plugs
            .borrow_mut()
            .get_or_insert_with(|| make_smart_indent_plugs(cx))
            .iter()
            .map(Plug::choice)
            .collect()
    })
}

fn make_smart_indent_plugs(cx: &App) -> Vec<Plug> {
    let Some(dirs) = crate::plugin_commands::search_dirs(cx) else {
        return Vec::new();
    };
    let Some(settings) =
        crate::doc_types::with_user(cx, |user| user.profile().map(PluginSettings::from_profile))
    else {
        return Vec::new();
    };
    if !settings.enabled {
        return Vec::new();
    }
    let consent = ConsentFile::load(&dirs.consent_file());
    let mut plugs = Vec::new();
    for (slot, rec) in settings.table.iter().enumerate() {
        if !rec.is_used() || rec.state == PluginState::Deleted || rec.name.is_empty() {
            continue;
        }
        let Some(def) = dirs.load_def(&rec.name, DEFAULT_LANGUAGE) else {
            continue;
        };
        if def.id != rec.id || def.unsupported().is_some() {
            continue;
        }
        let dir = dirs.plugin_dir(&rec.name);
        if !matches!(
            consent.consent_for_dir_cached(&def.id, dir.as_deref()),
            Consent::On
        ) {
            continue;
        }
        for plug in def.plugs.iter().filter(|p| p.jack == Jack::SmartIndent) {
            let Some(code) = plugin_commands::plug_code(slot, plug.index) else {
                continue;
            };
            plugs.push(Plug {
                label: plug.label.clone(),
                resident: def.resident,
                code: i32::from(code),
            });
        }
    }
    plugs
}

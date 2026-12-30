//! The menus of the AI log tab (`MenuKind::AiLog`): the menus the window shows while the log is the active tab.
//! They are small and have no Sakura function: an item runs one of the actions of [`super`].

use gpui::{Menu, MenuItem};
use matsu_i18n::tr;

use super::{Close, Copy, SelectAll};

/// The menus. `with_keys` writes the keys in the labels, as the menus of Windows and Linux do; the
/// native menu of macOS shows them itself from the key bindings.
pub(crate) fn menus(with_keys: bool) -> Vec<Menu> {
    let key = |text: &str| {
        if with_keys {
            crate::menu::after_name(text)
        } else {
            String::new()
        }
    };
    vec![Menu::new(tr!("menus-ai-log-title")).items([
        MenuItem::action(
            format!("{}{}", tr!("menus-ai-log-copy"), key("Ctrl+C")),
            Copy,
        ),
        MenuItem::action(
            format!("{}{}", tr!("menus-ai-log-select-all"), key("Ctrl+A")),
            SelectAll,
        ),
        MenuItem::separator(),
        MenuItem::action(
            format!("{}{}", tr!("menus-ai-log-close"), key("Ctrl+W")),
            Close,
        ),
    ])]
}

//! The menus of the preview tab (`MenuKind::Preview`): the menus the window shows while a preview is
//! the active tab. They are small and have no Sakura function: an item runs one of the actions of
//! [`super`], which the preview handles.

use gpui::{Menu, MenuItem};
use matsu_i18n::tr;

use super::{AsHtml, AsMarkdown, Close, Refresh, ToSource};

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
    vec![Menu::new(tr!("menus-preview-title")).items([
        MenuItem::action(
            format!("{}{}", tr!("menus-preview-refresh"), key("F5")),
            Refresh,
        ),
        MenuItem::action(
            format!("{}{}", tr!("menus-preview-to-source"), key("Esc")),
            ToSource,
        ),
        MenuItem::separator(),
        MenuItem::action(tr!("menus-preview-as-markdown"), AsMarkdown),
        MenuItem::action(tr!("menus-preview-as-html"), AsHtml),
        MenuItem::separator(),
        MenuItem::action(
            format!("{}{}", tr!("menus-preview-close"), key("Ctrl+W")),
            Close,
        ),
    ])]
}

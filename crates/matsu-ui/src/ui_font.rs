//! The font of the windows and the dialogs, and the language of the texts that gpui-component brings, by the language of
//! the program (ADR-0036, stage 4).
//!
//! What is drawn with the font of the theme (`Theme::font_family`) has the font that gpui-component chose, which is the
//! one of the OS. For Japanese and English that is all: the theme is not touched. The font of the OS may have no
//! Chinese characters, or draw them in the shapes of another language, so a Chinese display names a font for them,
//! when one of the known ones is installed; without one it is drawn as the others.
//!
//! Of the texts of gpui-component, MATSU Editor shows the menu of a right click in a field (Cut, Copy, Paste, Select All)
//! and the words in the box that chooses a color. It has them in English and Chinese, and not in Japanese.
//!
//! The text of a document (`view::text_font`) and the font of printing are settings of the user and do not change here.

use gpui::{App, Global, SharedString};
use gpui_component::Theme;
use matsu_config::location::Os;
use matsu_i18n::Language;

/// The font that the theme had before a language took another one. It is there only as long as it has another one.
struct ThemeFont(SharedString);

impl Global for ThemeFont {}

/// The fonts for the language, the best one first. None: the font of the theme is right.
fn families(language: Language, os: Os) -> &'static [&'static str] {
    match (language, os) {
        (Language::Japanese | Language::English, _) => &[],
        (Language::SimplifiedChinese, Os::Windows) => &["Microsoft YaHei UI"],
        (Language::SimplifiedChinese, Os::MacOs) => &["PingFang SC"],
        (Language::SimplifiedChinese, Os::Linux) => &[
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Source Han Sans SC",
            "WenQuanYi Micro Hei",
        ],
    }
}

/// The name that gpui-component has for the language; English for one that it does not have.
fn locale_of_components(language: Language) -> &'static str {
    match language {
        Language::Japanese | Language::English => "en",
        Language::SimplifiedChinese => "zh-CN",
    }
}

fn choose(language: Language, os: Os, installed: impl Fn(&str) -> bool) -> Option<&'static str> {
    families(language, os)
        .iter()
        .copied()
        .find(|family| installed(family))
}

/// Gives the theme the font of the language of the program, and gpui-component its language. Call it after
/// `gpui_component::init` and after a change of the language.
pub(crate) fn follow_language(cx: &mut App) {
    gpui_component::set_locale(locale_of_components(matsu_i18n::language()));
    let family = choose(matsu_i18n::language(), Os::current(), |family| {
        crate::view::text_font::installed(family, cx)
    });
    set(cx, family);
}

/// `None` puts back what the theme had at first.
fn set(cx: &mut App, family: Option<&'static str>) {
    let family: SharedString = match family {
        Some(family) => {
            if !cx.has_global::<ThemeFont>() {
                let own = Theme::global(cx).font_family.clone();
                cx.set_global(ThemeFont(own));
            }
            family.into()
        }
        None if cx.has_global::<ThemeFont>() => cx.remove_global::<ThemeFont>().0,
        None => return,
    };
    Theme::update(cx, |theme| theme.font_family = family);
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use matsu_i18n::Language::{English, Japanese, SimplifiedChinese};

    use super::*;

    const SYSTEMS: [Os; 3] = [Os::Windows, Os::MacOs, Os::Linux];

    #[test]
    fn only_chinese_names_a_font_and_only_one_that_is_installed() {
        for os in SYSTEMS {
            for language in [Japanese, English] {
                assert_eq!(choose(language, os, |_| true), None);
            }
            assert_eq!(choose(SimplifiedChinese, os, |_| false), None);
        }
        let first = |os| choose(SimplifiedChinese, os, |_| true);
        assert_eq!(first(Os::Windows), Some("Microsoft YaHei UI"));
        assert_eq!(first(Os::MacOs), Some("PingFang SC"));
        assert_eq!(first(Os::Linux), Some("Noto Sans CJK SC"));
        let only =
            |name: &'static str| choose(SimplifiedChinese, Os::Linux, move |family| family == name);
        for name in ["Noto Sans SC", "Source Han Sans SC", "WenQuanYi Micro Hei"] {
            assert_eq!(only(name), Some(name));
        }
    }

    #[gpui::test]
    fn the_font_of_the_theme_comes_back(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let family = |cx: &App| Theme::global(cx).font_family.clone();
            let own = family(cx);
            // the tests are in Japanese
            follow_language(cx);
            assert_eq!(family(cx), own);
            assert!(!cx.has_global::<ThemeFont>());
            for name in ["A", "B"] {
                set(cx, Some(name));
                assert_eq!(family(cx), name);
            }
            set(cx, None);
            assert_eq!(family(cx), own);
            assert!(!cx.has_global::<ThemeFont>());
        });
    }
}

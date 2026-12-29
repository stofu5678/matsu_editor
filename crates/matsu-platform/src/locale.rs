//! The language of the OS, for the first start of the program (ADR-0036).

/// The language that the user prefers in the OS, as a language tag (`ja-JP`): the language of the display on Windows, the
/// first of the preferred languages on macOS, and `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` or `LANG` on Linux. `None` when the
/// OS does not say.
pub fn preferred() -> Option<String> {
    sys_locale::get_locale()
}

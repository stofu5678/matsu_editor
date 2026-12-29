//! macOS and Linux: a program cannot open or close the IME (see the module documentation).

use matsu_i18n::tr;

use super::{Error, RawWindowHandle, Steps};

/// Why, in the language of the program.
fn why() -> &'static str {
    tr!("system-ime-unsupported")
}

pub(super) fn unsupported() -> Option<&'static str> {
    Some(why())
}

pub(super) fn apply(_: RawWindowHandle, _: Steps) -> Result<(), Error> {
    Err(Error::Unsupported(why()))
}

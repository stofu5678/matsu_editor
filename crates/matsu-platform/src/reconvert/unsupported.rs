//! macOS and Linux: a program cannot start a reconversion (see the module documentation).

use matsu_i18n::tr;

use super::{Error, RawWindowHandle, Reconvert};

/// Why, in the language of the program.
fn why() -> &'static str {
    tr!("system-reconvert-unsupported")
}

pub(super) fn query(_: RawWindowHandle, _: &mut Reconvert) -> Result<(), Error> {
    Err(Error::Unsupported(why()))
}

pub(super) fn set(_: RawWindowHandle, _: &Reconvert) -> Result<(), Error> {
    Err(Error::Unsupported(why()))
}

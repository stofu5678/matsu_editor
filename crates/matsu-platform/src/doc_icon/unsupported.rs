//! macOS and Linux: a program cannot change the icon of its window per document (see the module
//! documentation).

use std::path::Path;

use matsu_i18n::tr;

use super::{Error, RawWindowHandle};

/// Why, in the language of the program.
fn why() -> &'static str {
    tr!("system-doc-icon-unsupported")
}

pub(super) fn unsupported() -> Option<&'static str> {
    Some(why())
}

pub(super) fn set(_: RawWindowHandle, _: Option<&Path>) -> Result<(), Error> {
    Err(Error::Unsupported(why()))
}

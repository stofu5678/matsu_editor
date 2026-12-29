//! Linux (and other Unix without a native module): a program cannot place its own windows.

use matsu_i18n::tr;

use super::{Error, RawWindowHandle, Rect};

/// What cannot be done, and why.
fn placement() -> &'static str {
    tr!("system-window-placement")
}

pub(super) fn unsupported() -> Option<&'static str> {
    Some(placement())
}

pub(super) fn work_area(_: RawWindowHandle) -> Result<Rect, Error> {
    Err(Error::Unsupported(placement()))
}

pub(super) fn frame(_: RawWindowHandle) -> Result<Rect, Error> {
    Err(Error::Unsupported(placement()))
}

pub(super) fn is_minimized(_: RawWindowHandle) -> Result<bool, Error> {
    Err(Error::Unsupported(placement()))
}

pub(super) fn place(_: RawWindowHandle, _: Rect) -> Result<(), Error> {
    Err(Error::Unsupported(placement()))
}

pub(super) fn cascade_step() -> (i32, i32) {
    (30, 30)
}

pub(super) fn is_topmost(_: RawWindowHandle) -> Result<bool, Error> {
    Err(Error::Unsupported(tr!("system-window-topmost")))
}

pub(super) fn set_topmost(_: RawWindowHandle, _: bool) -> Result<(), Error> {
    Err(Error::Unsupported(tr!("system-window-topmost")))
}

pub(super) fn restore(_: RawWindowHandle) -> Result<(), Error> {
    Err(Error::Unsupported(tr!("system-window-restore")))
}

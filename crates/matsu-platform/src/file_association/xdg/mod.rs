//! The association on Linux: MIME types, `mimeapps.list` and the user's shared-mime-info XML. See
//! `system` for what is read and written.

pub(crate) mod mime_map;
pub(crate) mod mimeapps;
#[cfg(any(target_os = "linux", all(test, unix)))]
pub(crate) mod system;

#[cfg(test)]
mod tests;

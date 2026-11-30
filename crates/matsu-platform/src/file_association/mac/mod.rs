//! The association on macOS: the types that the app declares in its `Info.plist` (`uti_map`), and
//! "make MATSU the default app for this type" through `NSWorkspace` (`logic`, with the real calls
//! in `real`).
//!
//! The parts that are plain logic (the table of types, the text of the plist, the flows over a
//! [`logic::Workspace`]) are built for the tests of every OS; only macOS has the real workspace.

pub(crate) mod logic;
#[cfg(target_os = "macos")]
pub(crate) mod real;
pub(crate) mod uti_map;

#[cfg(test)]
mod tests;

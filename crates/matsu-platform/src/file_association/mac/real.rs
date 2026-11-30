//! The real [`Workspace`]: `NSWorkspace` and `UTType` of macOS.
//!
//! `UTType` (UniformTypeIdentifiers.framework) has no Rust crate in the workspace
//! (`objc2-uniform-type-identifiers` is not a dependency), so it is reached through the
//! Objective-C runtime by the name of the class; the `NSWorkspace` calls that take a content type
//! are sent the same way (their typed forms need that crate). The calls are those of macOS 12.
#![expect(
    unsafe_code,
    reason = "sends messages to Objective-C objects, which needs unsafe"
)]

use std::io;
use std::path::{Path, PathBuf};

use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{msg_send, sel};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSArray, NSError, NSString, NSURL};

use super::logic::{ContentType, Done, Workspace, app_bundle_of};
use crate::file_association::Ext;

pub(crate) struct Real;

/// `UTType(identifier)`.
fn type_with_identifier(class: &AnyClass, identifier: &str) -> Option<Retained<AnyObject>> {
    let name = NSString::from_str(identifier);
    // SAFETY: `+[UTType typeWithIdentifier:]` takes an `NSString` and returns a `UTType` or nil.
    unsafe { msg_send![class, typeWithIdentifier: &*name] }
}

/// `UTType(filenameExtension: ext, conformingTo: .data)`: the type the system has for the
/// extension (a dynamic type, `dyn.…`, when nobody declares it).
fn type_of_extension(ext: &str) -> Option<Retained<AnyObject>> {
    let class = AnyClass::get(c"UTType")?;
    let data = type_with_identifier(class, "public.data");
    let name = NSString::from_str(ext);
    // SAFETY: `+[UTType typeWithFilenameExtension:conformingToType:]` takes an `NSString` and a
    // `UTType` (or nil), and returns a `UTType` or nil.
    unsafe {
        msg_send![class, typeWithFilenameExtension: &*name, conformingToType: data.as_deref()]
    }
}

/// `UTType(identifier)` of a type that this program was told about by the system.
fn type_of_identifier(identifier: &str) -> Option<Retained<AnyObject>> {
    let class = AnyClass::get(c"UTType")?;
    type_with_identifier(class, identifier)
}

fn path_of(url: &NSURL) -> Option<PathBuf> {
    url.path().map(|p| PathBuf::from(p.to_string()))
}

impl Workspace for Real {
    fn check(&self) -> io::Result<()> {
        // Objective-C answers are autoreleased, and a worker thread has no pool of its own.
        autoreleasepool(|_| {
            let workspace = NSWorkspace::sharedWorkspace();
            // SAFETY: `respondsToSelector:` is understood by every object and takes a selector.
            let has_set: bool = unsafe {
                msg_send![&*workspace, respondsToSelector: sel!(setDefaultApplicationAtURL:toOpenContentType:completionHandler:)]
            };
            if has_set && AnyClass::get(c"UTType").is_some() {
                Ok(())
            } else {
                Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "making an application the default for a type needs macOS 12 or later",
                ))
            }
        })
    }

    fn bundle(&self) -> Option<PathBuf> {
        app_bundle_of(&std::env::current_exe().ok()?)
    }

    fn content_type(&self, ext: &Ext) -> Option<ContentType> {
        // Objective-C answers are autoreleased, and a worker thread has no pool of its own.
        autoreleasepool(|_| {
            let ty = type_of_extension(ext.as_str())?;
            // SAFETY: `identifier` of a `UTType` is an `NSString`.
            let identifier: Retained<NSString> = unsafe { msg_send![&*ty, identifier] };
            let text = type_of_identifier("public.text")?;
            // SAFETY: `conformsToType:` of a `UTType` takes a `UTType` and returns a `BOOL`.
            let is_text: bool = unsafe { msg_send![&*ty, conformsToType: &*text] };
            Some(ContentType {
                identifier: identifier.to_string(),
                is_text,
            })
        })
    }

    fn default_app(&self, type_id: &str) -> Option<PathBuf> {
        // Objective-C answers are autoreleased, and a worker thread has no pool of its own.
        autoreleasepool(|_| {
            let ty = type_of_identifier(type_id)?;
            let workspace = NSWorkspace::sharedWorkspace();
            // SAFETY: `URLForApplicationToOpenContentType:` takes a `UTType` and returns an `NSURL`
            // or nil (macOS 12; `check` has been asked).
            let url: Option<Retained<NSURL>> =
                unsafe { msg_send![&*workspace, URLForApplicationToOpenContentType: &*ty] };
            path_of(&*url?)
        })
    }

    fn apps_for(&self, type_id: &str) -> Vec<PathBuf> {
        // Objective-C answers are autoreleased, and a worker thread has no pool of its own.
        autoreleasepool(|_| {
            let Some(ty) = type_of_identifier(type_id) else {
                return Vec::new();
            };
            let workspace = NSWorkspace::sharedWorkspace();
            // SAFETY: `URLsForApplicationsToOpenContentType:` takes a `UTType` and returns an `NSArray`
            // of `NSURL` (macOS 12; `check` has been asked).
            let urls: Retained<NSArray<NSURL>> =
                unsafe { msg_send![&*workspace, URLsForApplicationsToOpenContentType: &*ty] };
            (0..urls.count())
                .filter_map(|i| path_of(&urls.objectAtIndex(i)))
                .collect()
        })
    }

    fn set_default(&self, app: &Path, type_id: &str, done: Done) {
        // Objective-C answers are autoreleased, and a worker thread has no pool of its own.
        autoreleasepool(|_| {
            let Some(ty) = type_of_identifier(type_id) else {
                done(Err(format!("macOS does not know the type {type_id}")));
                return;
            };
            let Some(app) = app.to_str() else {
                done(Err("the path of the application is not Unicode".to_owned()));
                return;
            };
            let url = NSURL::fileURLWithPath(&NSString::from_str(app));
            // The system calls the handler once, on a thread of its own, and may do so after a
            // confirmation of the user; `done` runs at most once.
            let done = std::sync::Mutex::new(Some(done));
            let handler = RcBlock::new(move |error: *mut NSError| {
                let Some(done) = done.lock().ok().and_then(|mut slot| slot.take()) else {
                    return;
                };
                // The system calls this on a thread of its own, with no pool that is ours to rely on.
                let result = autoreleasepool(|_| {
                    // SAFETY: the system passes nil or a valid `NSError` that lives through the call.
                    match unsafe { error.as_ref() } {
                        None => Ok(()),
                        Some(error) => Err(error.localizedDescription().to_string()),
                    }
                });
                done(result);
            });
            let workspace = NSWorkspace::sharedWorkspace();
            // SAFETY: `setDefaultApplicationAtURL:toOpenContentType:completionHandler:` takes the
            // `NSURL` of an application, a `UTType` and a block that takes an `NSError` or nil, and
            // copies the block; it returns at once (macOS 12; `check` has been asked).
            unsafe {
                let _: () = msg_send![
                    &*workspace,
                    setDefaultApplicationAtURL: &*url,
                    toOpenContentType: &*ty,
                    completionHandler: &*handler
                ];
            }
        })
    }
}

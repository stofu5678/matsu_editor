//! The part of the build scripts of `matsu` and `matsu-script` that embeds the version information
//! (`version.rc`) in their Windows programs. Each build script takes this file in with `#[path]`.

use std::path::PathBuf;

/// Compiles the resources of the program `name` (without `.exe`) and links them into the binaries of
/// the package: the resource lines in `head` (the icon, or nothing), then the version information
/// with `description` as its `FileDescription`. Does nothing unless the target is Windows.
pub fn embed(name: &str, description: &str, head: &str) {
    let template = PathBuf::from(env("CARGO_MANIFEST_DIR")).join("../../build-support/version.rc");
    println!("cargo:rerun-if-changed=../../build-support/windows_resource.rs");
    println!("cargo:rerun-if-changed=../../build-support/version.rc");
    // `cfg!(windows)` is about the machine that builds, so ask for the target.
    if !std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        return;
    }

    let version = env("CARGO_PKG_VERSION");
    // `FILEVERSION` takes four numbers: major, minor, patch and a build number (always 0 here).
    // A pre-release suffix ("0.14.0-rc.1") is left out of the numbers and kept in the text.
    let numbers: Vec<&str> = version
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .collect();
    assert!(
        numbers.len() == 3 && numbers.iter().all(|n| n.parse::<u16>().is_ok()),
        "the crate version {version} is not major.minor.patch"
    );

    let filled = std::fs::read_to_string(template)
        .expect("reading version.rc")
        .replace("@VERSION_COMMA@", &format!("{},0", numbers.join(",")))
        .replace("@VERSION@", &version)
        .replace("@DESCRIPTION@", description)
        .replace("@NAME@", name);
    let path = PathBuf::from(env("OUT_DIR")).join(format!("{name}.rc"));
    // The file is UTF-8; without the pragma the resource compiler reads it in the ANSI code page of
    // the machine that builds.
    std::fs::write(&path, format!("#pragma code_page(65001)\n{head}\n{filled}"))
        .expect("writing the resource file");
    embed_resource::compile(path, embed_resource::NONE)
        .manifest_required()
        .expect("embedding the resources failed");
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("Cargo did not set {name}"))
}

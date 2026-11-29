//! Builds the vendored Onigmo (see `onigmo/README.md`) and the C shim.

use std::path::Path;

/// Onigmo sources the UTF-8-only build needs.
const ONIGMO_SOURCES: &[&str] = &[
    "regcomp.c",
    "regenc.c",
    "regerror.c",
    "regexec.c",
    "regparse.c",
    "regsyntax.c",
    "regversion.c",
    "st.c",
    "enc/ascii.c",
    "enc/unicode.c",
    "enc/utf_8.c",
];

fn main() {
    let onigmo = Path::new("onigmo");
    let mut build = cc::Build::new();
    build
        .include("c") // our config.h
        .include(onigmo)
        .include(onigmo.join("enc/unicode"))
        // Static link: no dllimport/dllexport decoration on MSVC.
        .define("ONIG_EXTERN", "extern")
        .warnings(false)
        .file("c/shim.c");
    for source in ONIGMO_SOURCES {
        build.file(onigmo.join(source));
    }
    // GCC 15 compiles C as C23 by default: `()` means `(void)` there, and `bool`, `true` and `false`
    // are keywords. Onigmo was written for C99/C11 and breaks under C23, so ask for GNU C17 where the
    // compiler takes the flag. MSVC has its own switch and needs none.
    if !build.get_compiler().is_like_msvc() {
        build.flag_if_supported("-std=gnu17");
    }
    if build.get_compiler().is_like_msvc() {
        // MSVC spells the keyword __inline in C; Onigmo uses plain `inline`.
        build.define("inline", "__inline");
    }
    build.compile("onigmo");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=c");
    println!("cargo:rerun-if-changed=onigmo");
}

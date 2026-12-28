//! Embeds the icon (`matsu.rc`) and the version information (`build-support/`) in matsu.exe. Other
//! OSes need nothing here.

#[path = "../../build-support/windows_resource.rs"]
mod windows_resource;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=matsu.rc");
    println!("cargo:rerun-if-changed=../../assets/icons/matsu_editor.ico");

    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR"),
    );
    // The resource compiler reads forward slashes in a string, but takes a backslash as an escape.
    let icon = manifest_dir
        .join("../../assets/icons/matsu_editor.ico")
        .to_string_lossy()
        .replace('\\', "/");
    let head = std::fs::read_to_string(manifest_dir.join("matsu.rc"))
        .expect("reading matsu.rc")
        .replace("@ICON@", &icon);

    windows_resource::embed("matsu", "MATSU Editor", &head);
}

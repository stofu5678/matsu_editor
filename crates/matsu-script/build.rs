//! Embeds the version information in matsu-script.exe (`build-support/`). Other OSes need nothing
//! here.

#[path = "../../build-support/windows_resource.rs"]
mod windows_resource;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    windows_resource::embed("matsu-script", "MATSU Editor のマクロ実行", "");
}

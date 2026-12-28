//! The built `matsu-script.exe` has the version information of `build-support/version.rc`.
#![cfg(windows)]
// Win32 calls (the version functions).
#![expect(
    unsafe_code,
    reason = "calls the Windows API through FFI, which needs unsafe"
)]

include!("../../../build-support/version_info_test.rs");

#[test]
fn matsu_script_exe_has_the_version_information() {
    check_version_info(
        env!("CARGO_BIN_EXE_matsu-script"),
        "matsu-script",
        "MATSU Editor のマクロ実行",
    );
}

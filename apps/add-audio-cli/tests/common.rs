//! Test helpers shared by the `add-audio-cli` integration test binaries.

use std::ffi::OsString;

/// Nextest archives relocate binaries; plain Cargo keeps the compile-time path valid.
pub fn add_audio_cli_binary() -> OsString {
    std::env::var_os("NEXTEST_BIN_EXE_add_audio_cli")
        .or_else(|| std::env::var_os("NEXTEST_BIN_EXE_add_audio-cli"))
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_add-audio-cli").into())
}

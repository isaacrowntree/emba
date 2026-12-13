//! Fuzz target: `emba::fuzz::xmp` (see src/fuzz.rs). `cargo xtask fuzz xmp [secs]`.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| emba::fuzz::xmp(data));

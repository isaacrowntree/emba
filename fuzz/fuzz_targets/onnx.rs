//! Fuzz target: `emba::fuzz::onnx` (see src/fuzz.rs). `cargo xtask fuzz onnx [secs]`.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| emba::fuzz::onnx(data));

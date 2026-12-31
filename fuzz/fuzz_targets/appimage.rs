#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| squishy_fuzz::appimage(data));

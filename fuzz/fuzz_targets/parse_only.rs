#![no_main]
use libfuzzer_sys::fuzz_target;
use tt_core::parse_line;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        // Just try to parse, don't check roundtrip
        let _ = parse_line(s);
        // We don't assert anything - we're just looking for panics
    }
});
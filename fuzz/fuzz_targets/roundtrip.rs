#![no_main]
use libfuzzer_sys::fuzz_target;
use tt_core::{parse_line, to_string};

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        // 1) parse
        if let Ok(t1) = parse_line(s) {
            // 2) serialise then parse again
            let ser = to_string(&t1);
            if let Ok(t2) = parse_line(&ser) {
                // property: round-trip is idempotent
                assert_eq!(t1, t2);
            }
        }
    }
});

#![no_main]
use libfuzzer_sys::fuzz_target;
use tt_core::{parse_line, to_string};

/// Check if a string contains at least one multibyte character
fn has_multibyte_char(s: &str) -> bool {
    s.chars().any(|c| c.len_utf8() > 1)
}

/// Ensure that every component in a triple-formatted string has at least one
/// multibyte character, to test UTF-8 handling thoroughly
fn ensure_unicode_components(s: &str) -> Option<String> {
    let parts: Vec<&str> = s.split('|').collect();
    if parts.len() != 3 {
        return None; // Not a valid triple format
    }

    let mut subject = parts[0].trim().to_string();
    let mut predicate = parts[1].trim().to_string();
    let mut object = parts[2].trim().to_string();

    // Insert multibyte characters if needed
    if !has_multibyte_char(&subject) {
        subject.push('α'); // Greek alpha
    }
    if !has_multibyte_char(&predicate) {
        predicate.push('β'); // Greek beta
    }
    if !has_multibyte_char(&object) {
        object.push('γ'); // Greek gamma
    }

    // Reconstruct the triple with Unicode components
    Some(format!("{} | {} | {}", subject, predicate, object))
}

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        // Ensure input has Unicode characters in each component
        if let Some(unicode_s) = ensure_unicode_components(s) {
            // Try to parse the Unicode-enriched input
            if let Ok(t1) = parse_line(&unicode_s) {
                // Serialize and parse again
                let ser = to_string(&t1);
                if let Ok(t2) = parse_line(&ser) {
                    // Round-trip should be idempotent
                    assert_eq!(t1, t2);
                }
            }
        }
    }
});
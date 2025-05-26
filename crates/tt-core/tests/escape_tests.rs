use proptest::prelude::*;
use tt_core::{parse_line, to_string, Triple, Value};
use tt_test::gens::*;

// Simple escape sequence tests
#[test]
fn test_basic_escape_handling() {
    // Test each escape sequence individually
    let pipe_escape = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("value with | pipe".to_string()),
    );
    
    let backslash_escape = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("value with \\ backslash".to_string()),
    );
    
    let newline_escape = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("value with \n newline".to_string()),
    );
    
    // Test serialization and parsing for each escape type
    for triple in [pipe_escape, backslash_escape, newline_escape] {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        assert_eq!(triple, parsed);
    }
}

#[test]
fn test_multiple_escapes() {
    // Test a string with all escape types combined
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("a|b\\c\nd|e\\f\ng|h".to_string()),
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).unwrap();
    
    if let Value::Str(parsed_str) = &parsed.object {
        assert_eq!("a|b\\c\nd|e\\f\ng|h", parsed_str);
    } else {
        panic!("Expected string value");
    }
}

#[test]
fn test_consecutive_escapes() {
    // Test consecutive escape sequences
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("\\\\||\n\n".to_string()),
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).unwrap();
    
    if let Value::Str(parsed_str) = &parsed.object {
        assert_eq!("\\\\||\n\n", parsed_str);
    } else {
        panic!("Expected string value");
    }
}

// Property-based tests for escape handling
proptest! {
    #[test]
    fn test_escaped_string_roundtrip(s in escaped_string()) {
        // Whitespace is preserved in string values for round-trip fidelity
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(s.clone()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(parsed_str) = &parsed.object {
            // Account for the parser's trimming behavior:
            // - Leading spaces are trimmed from objects (per spec)
            // - Trailing spaces are preserved (for round-trip fidelity)
            // - Whitespace-only strings become a single space
            let expected = if s.trim_start_matches(' ').is_empty() {
                // Whitespace-only strings become a single space
                " ".to_string()
            } else {
                // Leading spaces are trimmed, trailing spaces preserved
                s.trim_start_matches(' ').to_string()
            };
            
            prop_assert_eq!(&expected, parsed_str);
        } else {
            prop_assert!(false, "Expected string value");
        }
    }
    
    #[test]
    fn test_escapes_in_all_components(
        // Use non-empty subject and predicate without leading/trailing whitespace
        // since the parser trims whitespace from subjects and predicates
        subject in escaped_string().prop_filter("valid subject", |s| !s.trim().is_empty() && s.trim() == s),
        predicate in escaped_string().prop_filter("valid predicate", |s| !s.trim().is_empty() && s.trim() == s),
        object in escaped_string()
    ) {
        // Create a triple with escapes in all components
        let triple = Triple::new(
            subject.clone(),
            predicate.clone(),
            Value::Str(object.clone()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Verify all components match after round trip
        prop_assert_eq!(subject, parsed.subject);
        prop_assert_eq!(predicate, parsed.predicate);
        if let Value::Str(parsed_str) = &parsed.object {
            // Account for the parser's trimming behavior:
            // - Leading spaces are trimmed from objects (per spec)
            // - Trailing spaces are preserved (for round-trip fidelity)
            // - Whitespace-only strings become a single space
            let expected = if object.trim_start_matches(' ').is_empty() {
                // Whitespace-only strings become a single space
                " ".to_string()
            } else {
                // Leading spaces are trimmed, trailing spaces preserved
                object.trim_start_matches(' ').to_string()
            };
            
            prop_assert_eq!(&expected, parsed_str);
        } else {
            prop_assert!(false, "Expected string value");
        }
    }
    
    #[test]
    fn test_random_escape_positions(
        // Use alphanumeric text to avoid whitespace-only strings
        text in "[a-zA-Z0-9]{1,50}",
        positions in prop::collection::vec(any::<usize>(), 1..10)
    ) {
        // Insert escape sequences at random positions
        let mut chars: Vec<char> = text.chars().collect();
        let escape_chars = vec!['|', '\\', '\n'];
        
        for pos in positions {
            if pos < chars.len() {
                let escape_char = escape_chars[pos % escape_chars.len()];
                chars.insert(pos, escape_char);
            }
        }
        
        let result: String = chars.into_iter().collect();
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(result.clone()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(parsed_str) = &parsed.object {
            prop_assert_eq!(&result, parsed_str);
        }
    }
}

#[test]
fn test_invalid_escape_sequences() {
    // Only trailing backslash is considered an invalid escape
    // and should cause a parse error
    assert!(parse_line("subject | predicate | value with \\").is_err(),
            "Trailing backslash should cause error");
    
    // Unknown escape sequences are preserved (backslash + character)
    // This ensures Windows paths like C:\Program Files work correctly
    let preserved_escapes = [
        // Unknown escape sequence 'a'
        ("subject | predicate | value with \\a invalid", "value with \\a invalid"),
        // Unknown escape sequence 'z'
        ("subject | predicate | value with \\z invalid", "value with \\z invalid"),
        // Tab escape (not in spec)
        ("subject | predicate | value with \\t invalid", "value with \\t invalid"),
        // Windows path
        ("subject | predicate | C:\\Program Files\\App", "C:\\Program Files\\App"),
    ];
    
    for (input, expected_object) in preserved_escapes {
        let triple = parse_line(input).unwrap();
        assert_eq!(triple.object, Value::Str(expected_object.into()),
                  "Unknown escape sequences should be preserved: {}", input);
    }
}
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
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(s.clone()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(parsed_str) = &parsed.object {
            prop_assert_eq!(&s, parsed_str);
        } else {
            prop_assert!(false, "Expected string value");
        }
    }
    
    #[test]
    fn test_escapes_in_all_components(
        subject in escaped_string(),
        predicate in escaped_string(),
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
            prop_assert_eq!(&object, parsed_str);
        } else {
            prop_assert!(false, "Expected string value");
        }
    }
    
    #[test]
    fn test_random_escape_positions(
        text in "[a-zA-Z0-9 ]{1,50}",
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
    // Invalid escape sequences should cause parse errors
    let invalid_escapes = [
        "subject | predicate | value with \\a invalid",
        "subject | predicate | value with \\z invalid",
        "subject | predicate | value with \\t invalid",
        "subject | predicate | value with \\",  // Trailing backslash
    ];
    
    for input in invalid_escapes {
        assert!(parse_line(input).is_err(), "Should error on invalid escape: {}", input);
    }
}
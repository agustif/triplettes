use tt_core::{parse_line, to_string, Triple, Value};

/// Tests that verify escape sequence handling is correct
/// These regression tests ensure that special characters are properly
/// escaped during serialization and unescaped during parsing.

/// Test basic escape sequences in string values
#[test]
fn test_basic_escape_sequences() {
    let test_cases = [
        // Basic pipe escape
        ("|", "\\|"),
        // Basic backslash escape
        ("\\", "\\\\"),
        // Basic newline escape
        ("\n", "\\n"),
        // Multiple escapes
        ("a|b\\c\nd", "a\\|b\\\\c\\nd"),
        // Consecutive escapes
        ("||\\\\", "\\|\\|\\\\\\\\"),
    ];
    
    for (input, expected_escaped) in test_cases {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(input.to_string()),
        );
        
        let serialized = to_string(&triple);
        
        // Verify the serialized form contains the properly escaped string
        assert!(serialized.contains(expected_escaped), 
               "Expected '{}' to be serialized to contain '{}'", input, expected_escaped);
        
        // When parsed back, we should get the original
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, input, "Parsed value doesn't match original for '{}'", input);
        } else {
            panic!("Expected string value");
        }
    }
}

/// Test escapes in subject and predicate components
#[test]
fn test_escapes_in_all_components() {
    let test_cases = [
        // Pipe in subject
        ("sub|ject", "pred", "obj"),
        // Backslash in subject
        ("sub\\ject", "pred", "obj"),
        // Newline in subject
        ("sub\nject", "pred", "obj"),
        // Pipe in predicate
        ("subj", "pre|d", "obj"),
        // Backslash in predicate
        ("subj", "pre\\d", "obj"),
        // Newline in predicate
        ("subj", "pre\nd", "obj"),
        // Special chars in all components
        ("s|u\nbj\\", "p|r\ned\\", "o|b\nj\\"),
    ];
    
    for (subject, predicate, object) in test_cases {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Str(object.to_string()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Verify all components match after roundtrip
        assert_eq!(parsed.subject, subject);
        assert_eq!(parsed.predicate, predicate);
        
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, object);
        } else {
            panic!("Expected string value");
        }
    }
}

/// Test repeated serialization and parsing to ensure stability
#[test]
fn test_escape_roundtrip_stability() {
    let original_triples = [
        Triple::new(
            "sub|ject".to_string(),
            "pre\\dicate".to_string(),
            Value::Str("ob\nject".to_string()),
        ),
        Triple::new(
            "a|b\\c\nd".to_string(),
            "w|x\\y\nz".to_string(),
            Value::Str("1|2\\3\n4".to_string()),
        ),
    ];
    
    for original in &original_triples {
        // First roundtrip
        let serialized1 = to_string(original);
        let parsed1 = parse_line(&serialized1).unwrap();
        
        // Second roundtrip
        let serialized2 = to_string(&parsed1);
        let parsed2 = parse_line(&serialized2).unwrap();
        
        // Third roundtrip
        let serialized3 = to_string(&parsed2);
        let parsed3 = parse_line(&serialized3).unwrap();
        
        // All should be equal
        assert_eq!(*original, parsed1);
        assert_eq!(parsed1, parsed2);
        assert_eq!(parsed2, parsed3);
        
        // Serialized forms should be stable too
        assert_eq!(serialized1, serialized2);
        assert_eq!(serialized2, serialized3);
    }
}

/// Test escape sequence handling according to spec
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
    ];
    
    for (input, expected_object) in preserved_escapes {
        let triple = parse_line(input).unwrap();
        assert_eq!(triple.object, Value::Str(expected_object.into()),
                  "Unknown escape sequences should be preserved: {}", input);
    }
}

/// Test edge cases with multiple special characters
#[test]
fn test_escape_edge_cases() {
    let edge_cases = [
        // Just special characters
        ("|\\|\n", "|\\|\n", "|\\|\n"),
        // Alternating special characters
        ("|\\\n|\\\n", "|\\\n|\\\n", "|\\\n|\\\n"),
    ];
    
    for (subject, predicate, object) in edge_cases {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Str(object.to_string()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Verify components match
        assert_eq!(parsed.subject, subject);
        assert_eq!(parsed.predicate, predicate);
        
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, object);
        } else {
            panic!("Expected string value");
        }
    }
    
    // Test empty components
    let empty_components = [
        ("", "pred", "obj"),
        ("subj", "", "obj"),
    ];
    
    for (subject, predicate, object) in empty_components {
        // Empty subject and predicate should be rejected by the parser
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Str(object.to_string()),
        );
        
        let serialized = to_string(&triple);
        assert!(parse_line(&serialized).is_err(), 
               "Empty subject/predicate should cause error: {:?}", triple);
    }
    
    // Test empty object (current implementation preserves as a single space)
    let triple = Triple::new(
        "subj".to_string(),
        "pred".to_string(),
        Value::Str("".to_string()),
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed.object, Value::Str(" ".into()),
              "Empty object should be preserved as a single space");
}
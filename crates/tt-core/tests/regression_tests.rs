use proptest::prelude::*;
use tt_core::{parse_line, to_string, Triple, Value};

// Regression tests for edge cases in Triplettes format

/// Test negative zero (-0.0) handling - it gets coerced to Int(0)
#[test]
fn test_negative_zero_regression() {
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Float(-0.0),
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).unwrap();
    
    // -0.0 should be serialized as "0" and parsed back as Int(0)
    assert_eq!(parsed.subject, "subject");
    assert_eq!(parsed.predicate, "predicate");
    assert_eq!(parsed.object, Value::Int(0));
}

/// Test large floating point values that may get parsed as integers
#[test]
fn test_large_float_regression() {
    // Large float value that previously caused issues
    let large_float = 3.706494206206613e16;
    
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Float(large_float),
    );
    
    let serialized = to_string(&triple);
    
    // This should parse back as a Float, not an Int
    let parsed = parse_line(&serialized).unwrap();
    
    // Verify that the type is preserved (should be Float)
    match parsed.object {
        Value::Float(f) => {
            assert_eq!(f, large_float);
        },
        _ => panic!("Expected Float, got {:?}", parsed.object),
    }
}

/// Test escape sequence handling
#[test]
fn test_escape_sequence_regression() {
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
            assert_eq!(s, input);
        } else {
            panic!("Expected string value");
        }
    }
}

/// Test whitespace handling (it gets trimmed)
#[test]
fn test_whitespace_regression() {
    let test_cases = [
        // Leading whitespace
        (" value", "value"),
        // Trailing whitespace
        ("value ", "value"),
        // Both leading and trailing whitespace
        (" value ", "value"),
        // Multiple spaces
        ("  value  ", "value"),
        // Tabs
        ("\tvalue\t", "value"),
    ];
    
    for (input, expected) in test_cases {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(input.to_string()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // The parser trims whitespace, so the parsed value should be the trimmed string
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, expected);
        } else {
            panic!("Expected string value");
        }
    }
}

/// Test that property format is preserved through serialization
#[test]
fn test_format_preservation_regression() {
    let original = "subject | predicate | object";
    let triple = parse_line(original).unwrap();
    let serialized = to_string(&triple);
    
    // The canonical format should be preserved
    assert_eq!(serialized, original);
}

/// Test all value types are preserved
#[test]
fn test_value_type_preservation() {
    let test_cases = [
        // String
        (Value::Str("string".to_string()), Value::Str("string".to_string())),
        // Integer
        (Value::Int(42), Value::Int(42)),
        // Float (not -0.0 or integer-like)
        (Value::Float(3.14159), Value::Float(3.14159)),
        // Boolean true
        (Value::Bool(true), Value::Bool(true)),
        // Boolean false
        (Value::Bool(false), Value::Bool(false)),
        // Null
        (Value::Null, Value::Null),
    ];
    
    for (input, expected) in test_cases {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            input.clone(),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        assert_eq!(parsed.object, expected);
    }
}

/// Test edge cases in type coercion
#[test]
fn test_type_coercion_regression() {
    let test_cases = [
        // Numeric strings coerce to Int
        ("42", Value::Int(42)),
        // Float strings coerce to Float
        ("3.14", Value::Float(3.14)),
        // "true"/"false" coerce to Bool
        ("true", Value::Bool(true)),
        ("false", Value::Bool(false)),
        // "null" coerces to Null
        ("null", Value::Null),
        // Other strings remain Str
        ("not a number", Value::Str("not a number".to_string())),
    ];
    
    for (input_str, expected) in test_cases {
        let input = format!("subject | predicate | {}", input_str);
        let parsed = parse_line(&input).unwrap();
        
        assert_eq!(parsed.object, expected, 
                  "Expected '{}' to coerce to {:?}", input_str, expected);
    }
}

proptest! {
    /// Test roundtrip with negative numbers
    #[test]
    fn test_negative_numbers_roundtrip(
        negative_int in -1000000..0i64,
        negative_float in proptest::num::f64::NEGATIVE
            .prop_filter("must be finite", |f| f.is_finite() && *f != -0.0)
    ) {
        // Test with negative integer
        let int_triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Int(negative_int),
        );
        
        let serialized = to_string(&int_triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(int_triple, parsed);
        
        // Test with negative float
        let float_triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Float(negative_float),
        );
        
        let serialized = to_string(&float_triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(float_triple, parsed);
    }
    
    /// Test with very large/small floats that might lose precision
    #[test]
    fn test_extreme_float_values(
        // Very large but still finite float values
        large_float in proptest::num::f64::NORMAL
            .prop_filter("large and finite", |&f| f.abs() > 1e10 && f.is_finite())
    ) {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Float(large_float),
        );
        
        let serialized = to_string(&triple);
        
        // Parse back and check the type is preserved
        let parsed = parse_line(&serialized).unwrap();
        
        // Check type (should be Float)
        match parsed.object {
            Value::Float(_) => prop_assert!(true),
            _ => prop_assert!(false, "Expected Float, got {:?}", parsed.object),
        }
    }
}
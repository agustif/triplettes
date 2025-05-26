use proptest::prelude::*;
use tt_core::{parse_line, to_string, Triple, Value};

// A smaller, focused set of property tests for the Triple format
proptest! {
    // Basic roundtrip test with non-problematic values
    #[test]
    fn test_basic_triple_roundtrip(
        subject in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        predicate in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        object in "[a-zA-Z][a-zA-Z0-9]{1,10}"
    ) {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Str(object.to_string()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test with numeric values
    #[test]
    fn test_numeric_roundtrip(
        subject in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        predicate in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        value in -1000..1000i64
    ) {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Int(value),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test with float values (avoiding -0.0)
    #[test]
    fn test_float_roundtrip(
        subject in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        predicate in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        value in proptest::num::f64::NORMAL
            .prop_filter("not negative zero", |&f| f != -0.0)
            .prop_filter("must be finite", |&f| f.is_finite())
    ) {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Float(value),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test with boolean values
    #[test]
    fn test_boolean_roundtrip(
        subject in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        predicate in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        value in proptest::bool::ANY
    ) {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Bool(value),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test with null value
    #[test]
    fn test_null_roundtrip(
        subject in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        predicate in "[a-zA-Z][a-zA-Z0-9]{1,10}"
    ) {
        let triple = Triple::new(
            subject.to_string(),
            predicate.to_string(),
            Value::Null,
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test special -0.0 case
    #[test]
    fn test_negative_zero_handling(_dummy in Just(())) {
        // -0.0 should be preserved as Float(-0.0) through round-trip serialization
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Float(-0.0),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Expected behavior: -0.0 is preserved as Float(-0.0)
        prop_assert_eq!(parsed.subject, "subject");
        prop_assert_eq!(parsed.predicate, "predicate");
        prop_assert_eq!(parsed.object, Value::Float(-0.0));
    }
}

#[test]
fn test_simple_escapes() {
    let cases = [
        // Simple string with no escapes
        ("simple", "simple"),
        // Pipe character needs escaping
        ("with|pipe", "with\\|pipe"),
        // Backslash needs escaping
        ("with\\backslash", "with\\\\backslash"),
        // Newline needs escaping
        ("with\nnewline", "with\\nnewline")
    ];
    
    for (input, expected_escaped) in cases {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(input.to_string()),
        );
        
        let serialized = to_string(&triple);
        
        // The serialized form should contain the properly escaped string
        assert!(serialized.contains(expected_escaped), 
                "Expected '{}' to be serialized to contain '{}'", input, expected_escaped);
                
        // And when parsed back, we should get the original
        let parsed = parse_line(&serialized).unwrap();
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, input);
        } else {
            panic!("Expected string value");
        }
    }
}
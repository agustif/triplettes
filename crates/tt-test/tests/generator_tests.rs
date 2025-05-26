use proptest::prelude::*;
use tt_core::{parse_line, to_string, Triple, Value};
use tt_test::gens::*;

proptest! {
    /// Test that identifiers are valid and don't contain pipes or spaces
    #[test]
    fn test_identifier_generation(id in identifier()) {
        prop_assert!(!id.is_empty());
        prop_assert!(!id.contains('|'));
        prop_assert!(!id.contains(' '));
        prop_assert!(id.len() <= 31);
        prop_assert!(id.chars().next().unwrap().is_alphabetic());
    }

    /// Test that simple strings are valid
    #[test]
    fn test_simple_string_generation(s in simple_string()) {
        prop_assert!(!s.is_empty());
        prop_assert!(!s.contains('|'));
        prop_assert!(!s.contains(' '));
        prop_assert!(s.len() <= 50);
    }

    /// Test that escaped strings can be round-tripped
    #[test]
    fn test_escaped_string_roundtrip(s in escaped_string()) {
        // Clone and trim the input string to match the expected behavior
        // Our parser preserves internal spaces but trims leading/trailing spaces
        let expected_str = s.trim_matches(' ').to_string();
        
        let triple = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(s.clone()));
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(parsed_str) = parsed.object {
            prop_assert_eq!(expected_str, parsed_str);
        } else {
            prop_assert!(false, "Expected string, got {:?}", parsed.object);
        }
    }

    /// Test that triple generators create valid triples
    #[test]
    fn test_triple_generation(triple in triple_any()) {
        // Triple should be serializable
        let serialized = to_string(&triple);
        
        // And parseable back
        let parsed = parse_line(&serialized);
        prop_assert!(parsed.is_ok());
        
        // In strict mode (default), numeric values are stored as strings
        // Only compare the relevant fields based on the type
        let parsed = parsed.unwrap();
        match &triple.object {
            Value::Int(i) => {
                prop_assert_eq!(parsed.subject, triple.subject);
                prop_assert_eq!(parsed.predicate, triple.predicate);
                
                // In strict mode, int becomes string
                let expected = Value::Str(i.to_string());
                prop_assert_eq!(parsed.object, expected);
            },
            Value::Float(f) => {
                prop_assert_eq!(parsed.subject, triple.subject);
                prop_assert_eq!(parsed.predicate, triple.predicate);
                
                // In strict mode, float becomes string
                // Handle float representation consistently with serialization
                let float_str = if f.fract() == 0.0 && f.is_finite() {
                    format!("{}.0", f)
                } else if f.is_nan() {
                    "NaN".to_string()
                } else if f.is_infinite() && *f > 0.0 {
                    "Infinity".to_string()
                } else if f.is_infinite() {
                    "-Infinity".to_string()
                } else {
                    f.to_string()
                };
                let expected = Value::Str(float_str);
                prop_assert_eq!(parsed.object, expected);
            },
            _ => {
                // For non-numeric values, exact match is expected
                prop_assert_eq!(triple, parsed);
            }
        }
    }

    /// Test triples with escapes
    #[test]
    fn test_triple_with_escapes(triple in triple_escaped()) {
        // Debug output to see what's being generated
        println!("ORIGINAL TRIPLE: {:?}", triple);
        println!("SUBJECT: '{}', PREDICATE: '{}', OBJECT: '{:?}'", 
                 triple.subject, triple.predicate, triple.object);
        
        // Create expected triple with trimmed components to match parser behavior
        let expected_triple = Triple::new(
            triple.subject.trim_matches(' ').to_string(),
            triple.predicate.trim_matches(' ').to_string(),
            match &triple.object {
                Value::Str(s) => Value::Str(s.trim_matches(' ').to_string()),
                _ => triple.object.clone(),
            }
        );
        
        let serialized = to_string(&triple);
        println!("SERIALIZED: '{}'", serialized);
        
        // Parse and handle errors more gracefully for debugging
        match parse_line(&serialized) {
            Ok(parsed) => {
                println!("PARSED OK: {:?}", parsed);
                prop_assert_eq!(expected_triple, parsed);
            },
            Err(e) => {
                println!("PARSE ERROR: {:?}", e);
                // Still fail the test but with better diagnostics
                panic!("Failed to parse serialized triple: {:?}", e);
            }
        }
    }

    /// Test unicode string generation and limits
    #[test]
    fn test_unicode_string(s in unicode_string()) {
        // Should be valid Unicode
        prop_assert!(s.chars().count() <= 256);
        
        // Should be usable in a triple
        let triple = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(s));
        let serialized = to_string(&triple);
        prop_assert!(parse_line(&serialized).is_ok());
    }

    /// Test large string generation
    #[test]
    fn test_large_string(s in large_string()) {
        // Should be within size limits
        prop_assert!(s.len() >= 100);
        prop_assert!(s.len() <= 2000);
        
        // Should be valid UTF-8
        prop_assert_eq!(s.clone(), String::from_utf8_lossy(s.as_bytes()));
    }
    
    /// Test any_value generation
    #[test]
    fn test_value_generation(v in any_value()) {
        // Value should be serializable in a triple
        let triple = Triple::new("subject".to_string(), "predicate".to_string(), v.clone());
        let serialized = to_string(&triple);
        
        // And parseable back to a value
        let parsed = parse_line(&serialized).unwrap();
        
        // In strict mode (default), numeric strings stay as strings
        match &v {
            Value::Int(i) => {
                let expected = Value::Str(i.to_string());
                prop_assert_eq!(parsed.object, expected);
            },
            Value::Float(f) => {
                // Handle float representation consistently
                // Whole floats get .0 appended in serialization
                let float_str = if f.fract() == 0.0 && f.is_finite() {
                    format!("{}.0", f)
                } else {
                    f.to_string()
                };
                let expected = Value::Str(float_str);
                prop_assert_eq!(parsed.object, expected);
            },
            _ => {
                // For non-numeric values, expect exact match
                prop_assert_eq!(triple, parsed);
            }
        }
    }
}

#[test]
fn test_re_exports_work() {
    // This test simply verifies that the re-exports compile
    let _: proptest::strategy::BoxedStrategy<String> = identifier();
    let _: proptest::strategy::BoxedStrategy<String> = simple_string();
    let _: proptest::strategy::BoxedStrategy<String> = string_with_spaces();
    let _: proptest::strategy::BoxedStrategy<String> = escaped_string();
    let _: proptest::strategy::BoxedStrategy<String> = unicode_string();
    let _: proptest::strategy::BoxedStrategy<String> = large_string();
    let _: proptest::strategy::BoxedStrategy<Triple> = triple_any();
    let _: proptest::strategy::BoxedStrategy<Triple> = triple_escaped();
    let _: proptest::strategy::BoxedStrategy<Value> = any_value();
}
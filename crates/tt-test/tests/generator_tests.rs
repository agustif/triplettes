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
        let triple = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(s.clone()));
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        if let Value::Str(parsed_str) = parsed.object {
            prop_assert_eq!(s, parsed_str);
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
        
        // And should equal the original
        prop_assert_eq!(triple, parsed.unwrap());
    }

    /// Test triples with escapes
    #[test]
    fn test_triple_with_escapes(triple in triple_escaped()) {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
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
        let triple = Triple::new("subject".to_string(), "predicate".to_string(), v);
        let serialized = to_string(&triple);
        
        // And parseable back to the same value
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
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
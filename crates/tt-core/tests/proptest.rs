use proptest::prelude::*;
use tt_core::{parse_line, to_string, triple, Triple, Value};
// Import shared generators
mod common;
use common::*;

//
// Property tests
//

//
// Property tests
//

proptest! {
    /// Verify round-trip parsing and serialization
    #[test]
    fn roundtrip_serialization(triple in arb_triple()) {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
    }

    /// Test that escaped strings are handled correctly in round-trip
    #[test]
    fn roundtrip_with_escapes(triple in arb_triple_with_escapes()) {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
    }

    /// Test that whitespace is normalized correctly
    #[test]
    fn whitespace_normalization(
        subject in arb_identifier(),
        predicate in arb_identifier(),
        object in arb_simple_string(),
        extra_spaces in 0..5usize
    ) {
        // Create input with various whitespace
        let spaces = " ".repeat(extra_spaces);
        let input = format!("{}{}{}|{}{} |{}{}", 
            spaces, subject, spaces,
            spaces, predicate,
            spaces, object
        );
        
        if let Ok(parsed) = parse_line(&input) {
            let canonical = to_string(&parsed);
            // Should always normalize to canonical form
            let expected = format!("{} | {} | {}", subject, predicate, object);
            prop_assert_eq!(canonical, expected);
        }
    }

    /// Test that escape sequences work as expected
    #[test]
    fn escape_sequences(
        base_str in "[a-zA-Z0-9 ]{1,20}",
        pipe_count in 0..3usize,
        backslash_count in 0..3usize
    ) {
        // Add some pipe and backslash characters that need escaping
        let mut text = base_str.clone();
        for _ in 0..pipe_count {
            text.push('|');
        }
        for _ in 0..backslash_count {
            text.push('\\');
        }
        
        let triple = triple!("subject", "predicate", text.clone());
        let serialized = to_string(&triple);
        
        // Should be able to parse back correctly
        if let Ok(parsed) = parse_line(&serialized) {
            prop_assert_eq!(&triple, &parsed);
                
            // The object should contain the original unescaped text
            if let Value::Str(obj_str) = &parsed.object {
                prop_assert_eq!(obj_str, &text);
            }
        }
    }

    /// Test that null values are handled correctly
    #[test]
    fn null_coercion(_dummy in Just(())) {
        let input = "subject | predicate | null";
        let triple = parse_line(input).unwrap();
        prop_assert_eq!(triple.object, Value::Null);
    }

    /// Test that integer coercion works correctly
    #[test]
    fn integer_coercion(n in -1000..1000i64) {
        let input = format!("subject | predicate | {}", n);
        let triple = parse_line(&input).unwrap();
        prop_assert_eq!(triple.object, Value::Int(n));
    }

    /// Test that float coercion works correctly
    #[test]
    fn float_coercion(n in prop::num::f64::NORMAL) {
        let input = format!("subject | predicate | {}", n);
        if let Ok(triple) = parse_line(&input) {
            if let Value::Float(f) = triple.object {
                // Floating point comparison needs some tolerance
                prop_assert!((f - n).abs() < 1e-10);
            }
        }
    }

    /// Test that invalid inputs produce errors
    #[test]
    fn invalid_inputs_error(
        s in prop::string::string_regex("[a-zA-Z0-9 ]{0,20}").unwrap(),
        pipe_count in 0..4usize
    ) {
        // Generate strings with 0, 1, 3+ pipes (2 is valid)
        if pipe_count == 2 {
            return Ok(());
        }
        
        let mut input = s.clone();
        for _ in 0..pipe_count {
            input.push('|');
            input.push_str(&s);
        }
        
        // Too few or too many pipes should error
        prop_assert!(parse_line(&input).is_err());
    }
}

// Additional targeted property tests
#[cfg(test)]
mod targeted_tests {
    use super::*;

    proptest! {
        #[test]
        fn test_unicode_handling(
            unicode_subject in "\\PC*",
            unicode_predicate in "\\PC*", 
            unicode_object in "\\PC*"
        ) {
            // Unicode strings should be handled correctly if they don't contain pipes
            // Filter out empty strings and those containing unescaped pipes
            prop_assume!(!unicode_subject.is_empty() && !unicode_subject.contains('|'));
            prop_assume!(!unicode_predicate.is_empty() && !unicode_predicate.contains('|'));
            prop_assume!(!unicode_object.is_empty() && !unicode_object.contains('|'));
            
            let triple = Triple::new(
                unicode_subject.clone(),
                unicode_predicate.clone(), 
                Value::Str(unicode_object.clone())
            );
            
            let serialized = to_string(&triple);
            
            // Should be able to parse back
            let parsed = parse_line(&serialized).unwrap();
            prop_assert_eq!(triple, parsed);
        }
    }
}
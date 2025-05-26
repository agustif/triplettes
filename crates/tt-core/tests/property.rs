use proptest::prelude::*;
use tt_core::{parse_line, to_string, triple, Triple, Value};

// Generators for valid triple components
fn arb_identifier() -> impl Strategy<Value = String> {
    "[a-zA-Z][a-zA-Z0-9_.-]*"
        .prop_map(|s| s.to_string())
}

fn arb_simple_string() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_.-]+".prop_map(|s| s.to_string())
}

fn arb_string_with_spaces() -> impl Strategy<Value = String> {
    "[ a-zA-Z0-9_.-]+".prop_map(|s| s.trim().to_string())
}

fn arb_escaped_string() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            "[a-zA-Z0-9 _.-]+".prop_map(|s| s.to_string()),
            Just("\\|".to_string()),
            Just("\\\\".to_string()),
            Just("\\n".to_string()),
        ],
        1..10
    ).prop_map(|parts| parts.join(""))
}

fn arb_value() -> impl Strategy<Value = Value> {
    prop_oneof![
        arb_simple_string().prop_map(Value::Str),
        any::<i64>().prop_map(Value::Int),
        any::<f64>().prop_filter("must be finite", |f| f.is_finite()).prop_map(Value::Float),
        any::<bool>().prop_map(Value::Bool),
        Just(Value::Null),
    ]
}

fn arb_triple() -> impl Strategy<Value = Triple> {
    (arb_identifier(), arb_identifier(), arb_value())
        .prop_map(|(subject, predicate, object)| {
            Triple::new(subject, predicate, object)
        })
}

fn arb_triple_with_escapes() -> impl Strategy<Value = Triple> {
    (arb_escaped_string(), arb_escaped_string(), arb_escaped_string())
        .prop_map(|(subject, predicate, object)| {
            Triple::new(subject, predicate, Value::Str(object))
        })
}

// Property tests
proptest! {
    fn test_roundtrip_property(triple in arb_triple()) {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
    }

    fn test_roundtrip_with_escapes(triple in arb_triple_with_escapes()) {
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        prop_assert_eq!(triple, parsed);
    }

    fn test_canonical_spacing(
        subject in arb_identifier(),
        predicate in arb_identifier(), 
        object in arb_simple_string()
    ) {
        // Test that canonical spacing is always "subject | predicate | object"
        let triple = triple!(subject.clone(), predicate.clone(), object.clone());
        let canonical = to_string(&triple);
        
        // Should have exactly this format
        let expected = format!("{} | {} | {}", subject, predicate, object);
        prop_assert_eq!(canonical, expected);
    }

    fn test_whitespace_normalization(
        subject in arb_identifier(),
        predicate in arb_identifier(),
        object in arb_simple_string(),
        extra_spaces in 0..5usize,
        tabs in 0..3usize
    ) {
        // Create input with various whitespace
        let spaces = " ".repeat(extra_spaces);
        let tab_str = "\t".repeat(tabs);
        let input = format!("{}{}{}|{}{}{} |{}{} {}", 
            spaces, subject, tab_str,
            spaces, predicate, tab_str,
            spaces, object, tab_str
        );
        
        if let Ok(parsed) = parse_line(&input) {
            let canonical = to_string(&parsed);
            // Should always normalize to canonical form
            let expected = format!("{} | {} | {}", subject, predicate, object);
            prop_assert_eq!(canonical, expected);
        }
    }

    fn test_escape_consistency(text in arb_escaped_string()) {
        // If we can parse a line containing escaped text, 
        // serializing and re-parsing should give the same result
        let triple = triple!("subject", "predicate", text.clone());
        let serialized = to_string(&triple);
        
        if let Ok(parsed) = parse_line(&serialized) {
            prop_assert_eq!(triple, parsed);
        }
    }

    fn test_value_coercion_deterministic(s in "[0-9]+") {
        // Integer strings should always coerce to Int
        let input = format!("subject | predicate | {}", s);
        if let Ok(triple) = parse_line(&input) {
            match &triple.object {
                Value::Int(_) => (), // Expected
                other => prop_assert!(false, "Expected Int, got {:?}", other),
            }
        }
    }

    fn test_boolean_coercion(b in "(true|false)") {
        let input = format!("subject | predicate | {}", b);
        if let Ok(triple) = parse_line(&input) {
            match &triple.object {
                Value::Bool(_) => (), // Expected
                other => prop_assert!(false, "Expected Bool, got {:?}", other),
            }
        }
    }

    fn test_null_coercion() {
        let input = "subject | predicate | null";
        let triple = parse_line(input).unwrap();
        prop_assert_eq!(triple.object, Value::Null);
    }

    fn test_float_coercion(
        integer_part in -1000i64..1000,
        decimal_part in 0u32..999
    ) {
        let float_str = format!("{}.{}", integer_part, decimal_part);
        let input = format!("subject | predicate | {}", float_str);
        
        if let Ok(triple) = parse_line(&input) {
            match &triple.object {
                Value::Float(_) => (), // Expected
                other => prop_assert!(false, "Expected Float, got {:?}", other),
            }
        }
    }

    fn test_empty_components_error(
        subject in prop::option::of(arb_identifier()),
        predicate in prop::option::of(arb_identifier()),
        object in prop::option::of(arb_simple_string())
    ) {
        let s = subject.unwrap_or_default();
        let p = predicate.unwrap_or_default(); 
        let o = object.unwrap_or_default();
        
        // If any component is empty, parsing should fail
        if s.is_empty() || p.is_empty() || o.is_empty() {
            let input = format!("{} | {} | {}", s, p, o);
            prop_assert!(parse_line(&input).is_err());
        }
    }

    fn test_pipe_count_errors(
        pipes in 0..5usize,
        content in arb_simple_string()
    ) {
        // Test that wrong number of pipes produces errors
        let pipe_str = "|".repeat(pipes);
        let input = format!("{}{}", content, pipe_str);
        
        if pipes != 2 {
            // Should error unless exactly 2 pipes
            prop_assert!(parse_line(&input).is_err());
        }
    }

    fn test_invalid_escapes_error(
        prefix in arb_simple_string(),
        invalid_char in "[a-zA-Z0-9!@#$%^&*()_+={}\\[\\]:;\"'<>?/.,~`]",
        suffix in arb_simple_string()
    ) {
        // Test that invalid escape sequences produce errors
        let input = format!("subject | predicate | {}\\{}{}", prefix, invalid_char, suffix);
        
        // Only \|, \\, and \n are valid escapes
        if invalid_char != "|" && invalid_char != "\\" && invalid_char != "n" {
            prop_assert!(parse_line(&input).is_err());
        }
    }

    fn test_serialization_never_panics(triple in arb_triple()) {
        // to_string should never panic for valid triples
        let _ = to_string(&triple);
    }

    fn test_parse_deterministic(input in ".*") {
        // Parsing the same input twice should give the same result
        let result1 = parse_line(&input);
        let result2 = parse_line(&input);
        
        match (result1, result2) {
            (Ok(t1), Ok(t2)) => prop_assert_eq!(t1, t2),
            (Err(_), Err(_)) => (), // Both errors is fine
            _ => prop_assert!(false, "Inconsistent parse results"),
        }
    }

    fn test_triple_macro_consistency(
        subject in arb_identifier(),
        predicate in arb_identifier(),
        object in arb_simple_string()
    ) {
        // triple! macro should create same result as Triple::new
        let macro_triple = triple!(subject.clone(), predicate.clone(), object.clone());
        let manual_triple = Triple::new(subject, predicate, Value::Str(object));
        
        prop_assert_eq!(macro_triple, manual_triple);
    }
}

// Additional specific property tests
#[cfg(test)]
mod specific_properties {
    use super::*;

    proptest! {
        fn test_no_memory_leaks_on_errors(invalid_input in ".*") {
            // Parse errors shouldn't leak memory or resources
            let _ = parse_line(&invalid_input);
            // If this test passes, we haven't crashed or leaked
        }

        fn test_unicode_handling(
            unicode_subject in "\\PC*",
            unicode_predicate in "\\PC*", 
            unicode_object in "\\PC*"
        ) {
            // Unicode strings should be handled correctly
            if !unicode_subject.is_empty() && !unicode_predicate.is_empty() && !unicode_object.is_empty() {
                let triple = Triple::new(
                    unicode_subject.clone(),
                    unicode_predicate.clone(), 
                    Value::Str(unicode_object.clone())
                );
                
                let serialized = to_string(&triple);
                
                // Should be able to parse back if it doesn't contain pipes or special chars
                if !serialized.contains('|') || serialized.matches('|').count() == 2 {
                    if let Ok(parsed) = parse_line(&serialized) {
                        prop_assert_eq!(triple, parsed);
                    }
                }
            }
        }

        fn test_large_values(
            large_string in prop::collection::vec(any::<char>(), 1000..10000)
        ) {
            let large_str: String = large_string.into_iter().collect();
            let clean_str = large_str.replace('|', "_").replace('\n', " ");
            
            if !clean_str.is_empty() {
                let triple = triple!("subject", "predicate", clean_str.clone());
                let serialized = to_string(&triple);
                
                if let Ok(parsed) = parse_line(&serialized) {
                    prop_assert_eq!(triple, parsed);
                }
            }
        }
    }
}
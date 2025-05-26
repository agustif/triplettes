use proptest::prelude::*;
use tt_core::{parse_line, to_string, Triple, Value};
use tt_test::gens::identifier;

// Very simple property test with minimal dependencies
#[test]
fn test_identifier_generation() {
    // Manually generate identifiers and verify they meet requirements
    let strategy = identifier();
    let mut runner = proptest::test_runner::TestRunner::default();
    
    for _ in 0..10 {
        let id = strategy
            .new_tree(&mut runner)
            .expect("Failed to generate value")
            .current();
            
        assert!(!id.is_empty());
        assert!(id.chars().next().unwrap().is_alphabetic());
        assert!(id.len() <= 31);
    }
}

#[test]
fn test_simple_roundtrip() {
    // Create a simple triple manually, no property testing
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("object".to_string()),
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(triple, parsed);
}

// Very minimal proptest to verify the basic machinery works
proptest! {
    #[test]
    fn simple_triple_roundtrip(
        s in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        p in "[a-zA-Z][a-zA-Z0-9]{1,10}",
        o in "[a-zA-Z][a-zA-Z0-9]{1,10}"  // Ensure it starts with a letter to avoid numeric coercion
    ) {
        let triple = Triple::new(
            s.to_string(),
            p.to_string(),
            Value::Str(o.to_string()),
        );
        
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        prop_assert_eq!(triple, parsed);
    }
    
    // Test that numeric strings are correctly coerced to Int values
    #[test]
    fn test_numeric_coercion(num in "[0-9]{1,5}") {
        // Create a triple with a numeric string object
        let input_triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(num.clone()),
        );
        
        let serialized = to_string(&input_triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Verify the numeric string was coerced to an Int
        match parsed.object {
            Value::Int(n) => {
                let expected = num.parse::<i64>().unwrap();
                prop_assert_eq!(n, expected);
            },
            other => prop_assert!(false, "Expected Int, got {:?}", other),
        }
    }
}
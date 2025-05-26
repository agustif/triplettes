use tt_core::{parse_line, to_string, Triple, Value};
use tt_test::{create_test_triple, get_test_triples, verify_roundtrip};

#[test]
fn test_helpers_work() {
    // Test that the helper functions work correctly
    let triple = create_test_triple();
    assert_eq!(triple.subject, "test_subject");
    assert_eq!(triple.predicate, "test_predicate");
    assert_eq!(triple.object, Value::Str("test_object".to_string()));
    
    // Test that the verification function works
    assert!(verify_roundtrip());
    
    // Test the test triples collection
    let triples = get_test_triples();
    assert_eq!(triples.len(), 4);
    assert_eq!(triples[0].subject, "user");
    assert_eq!(triples[0].predicate, "name");
}

#[test]
fn test_manual_roundtrip() {
    // Create a triple with each value type
    let triple_str = Triple::new(
        "test".to_string(),
        "string".to_string(),
        Value::Str("hello".to_string()),
    );
    let triple_int = Triple::new(
        "test".to_string(),
        "int".to_string(), 
        Value::Int(42),
    );
    let triple_float = Triple::new(
        "test".to_string(),
        "float".to_string(),
        Value::Float(3.14),
    );
    let triple_bool = Triple::new(
        "test".to_string(),
        "bool".to_string(),
        Value::Bool(true),
    );
    let triple_null = Triple::new(
        "test".to_string(),
        "null".to_string(),
        Value::Null,
    );
    
    // Test serialization and parsing for each type
    for triple in [triple_str, triple_bool, triple_null] {
        // These types don't involve coercion differences
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        assert_eq!(triple, parsed);
    }
    
    // Handle numeric types separately - they're serialized as strings by default
    // but can be explicitly wrapped
    {
        // Integer test
        let serialized = to_string(&triple_int);
        // Should contain explicit wrapper i(42)
        assert!(serialized.contains("i(42)"));
        let parsed = parse_line(&serialized).unwrap();
        assert_eq!(parsed.subject, "test");
        assert_eq!(parsed.predicate, "int");
        assert_eq!(parsed.object, Value::Int(42));
    }
    
    {
        // Float test
        let serialized = to_string(&triple_float);
        // Should contain explicit wrapper f(3.14)
        assert!(serialized.contains("f(3.14)"));
        let parsed = parse_line(&serialized).unwrap();
        assert_eq!(parsed.subject, "test");
        assert_eq!(parsed.predicate, "float");
        assert_eq!(parsed.object, Value::Float(3.14));
    }
}

#[test]
fn test_escapes_handling() {
    // Create a triple with escape sequences - using separate test cases
    let test_cases = [
        "simple value without escapes",
        "value with | pipe",
        "value with \\ backslash",
        "value with \n newline"
    ];
    
    for test_str in test_cases {
        let triple = Triple::new(
            "subject".to_string(),
            "predicate".to_string(),
            Value::Str(test_str.to_string()),
        );
        
        // Serialize and parse to verify escapes are handled correctly
        let serialized = to_string(&triple);
        let parsed = parse_line(&serialized).unwrap();
        
        // Verify the object contains the correct unescaped value
        if let Value::Str(s) = &parsed.object {
            assert_eq!(s, test_str);
        } else {
            panic!("Expected string value");
        }
    }
}
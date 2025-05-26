use tt_core::{parse_line, to_string, Triple, Value};

/// A simplified test file to verify basic escape sequence handling
/// This focuses on the core functionality without complex test cases

#[test]
fn test_simple_escaping() {
    // Test with a simple string that doesn't need escaping
    let simple_triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("object".to_string()),
    );
    
    let serialized = to_string(&simple_triple);
    assert_eq!(serialized, "subject | predicate | object");
    
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed, simple_triple);
}

#[test]
fn test_escaping_backslash() {
    // Test with a backslash in the object
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("object\\with\\backslash".to_string()),
    );
    
    let serialized = to_string(&triple);
    // Should contain escaped backslashes
    assert!(serialized.contains("object\\\\with\\\\backslash"));
    
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed, triple);
}

#[test]
fn test_escaping_newline() {
    // Test with a newline in the object
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("object\nwith\nnewlines".to_string()),
    );
    
    let serialized = to_string(&triple);
    // Should contain escaped newlines
    assert!(serialized.contains("object\\nwith\\nnewlines"));
    
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed, triple);
}

#[test]
fn test_subject_escaping() {
    // Test with a pipe in the subject
    let triple = Triple::new(
        "subject|with|pipes".to_string(),
        "predicate".to_string(),
        Value::Str("object".to_string()),
    );
    
    let serialized = to_string(&triple);
    println!("Serialized with pipes in subject: {}", serialized);
    
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed.subject, "subject|with|pipes");
    assert_eq!(parsed.predicate, "predicate");
    assert_eq!(parsed.object, Value::Str("object".to_string()));
}

#[test]
fn test_predicate_escaping() {
    // Test with a pipe in the predicate
    let triple = Triple::new(
        "subject".to_string(),
        "predicate|with|pipes".to_string(),
        Value::Str("object".to_string()),
    );
    
    let serialized = to_string(&triple);
    println!("Serialized with pipes in predicate: {}", serialized);
    
    let parsed = parse_line(&serialized).unwrap();
    assert_eq!(parsed.subject, "subject");
    assert_eq!(parsed.predicate, "predicate|with|pipes");
    assert_eq!(parsed.object, Value::Str("object".to_string()));
}
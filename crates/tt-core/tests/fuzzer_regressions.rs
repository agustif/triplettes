use tt_core::{parse_line, to_string, Triple, Value};

/// Regression tests for bugs found by fuzzing
/// These tests ensure that previously found bugs don't reappear

#[test]
fn test_control_character_preservation() {
    // The fuzzer found that control characters like \r (carriage return)
    // were being lost during roundtrip serialization/parsing
    
    // Test carriage return preservation
    let cr_triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("value with \r carriage return".to_string()),
    );
    
    let serialized = to_string(&cr_triple);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(cr_triple, parsed, "Carriage return should be preserved in roundtrip");
    
    // Test null byte preservation
    let null_triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str("value with \0 null byte".to_string()),
    );
    
    let serialized = to_string(&null_triple);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(null_triple, parsed, "Null byte should be preserved in roundtrip");
    
    // Test with exactly the failing pattern from the fuzzer
    let fuzzer_triple = Triple::new(
        "p".to_string(),
        "l \nse".to_string(),
        Value::Str("t)\0(1e[*\r".to_string()),
    );
    
    let serialized = to_string(&fuzzer_triple);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(fuzzer_triple, parsed, "Fuzzer pattern should be preserved in roundtrip");
    
    // Test with multiple control characters in all components
    let complex_triple = Triple::new(
        "sub\rject\0".to_string(),
        "pre\rdicate\0".to_string(),
        Value::Str("ob\rject\0\r\t".to_string()),
    );
    
    let serialized = to_string(&complex_triple);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(complex_triple, parsed, "Multiple control characters should be preserved");
}

#[test]
fn test_escaped_character_at_end() {
    // Test with escape sequences at the end of each component
    let escape_at_end = Triple::new(
        "subject\\".to_string(),
        "predicate|".to_string(),
        Value::Str("object\n".to_string()),
    );
    
    let serialized = to_string(&escape_at_end);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(escape_at_end, parsed, "Escape at end should be handled correctly");
}

#[test]
fn test_mixed_escapes_and_controls() {
    // Test with a mix of escape sequences and control characters
    let mixed = Triple::new(
        "sub\\|ject\r".to_string(),
        "pre\\|dicate\0".to_string(),
        Value::Str("ob\\|ject\r\0\t".to_string()),
    );
    
    let serialized = to_string(&mixed);
    let parsed = parse_line(&serialized).unwrap();
    
    assert_eq!(mixed, parsed, "Mix of escapes and control chars should be preserved");
}
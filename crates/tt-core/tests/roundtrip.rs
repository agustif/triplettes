use tt_core::{parse_line, to_string, Triple, Value};

#[test]
fn test_basic_roundtrip() {
    let original = "user | name | Alice";
    let parsed = parse_line(original).unwrap();
    let serialized = to_string(&parsed);
    assert_eq!(serialized, original);
}

#[test]
fn test_whitespace_handling() {
    let input = "  user  |  name  |  Alice  ";
    let expected = "user | name | Alice";
    let parsed = parse_line(input).unwrap();
    let serialized = to_string(&parsed);
    assert_eq!(serialized, expected);
}

#[test]
fn test_parse_components() {
    let parsed = parse_line("user | name | Alice").unwrap();
    assert_eq!(parsed.subject, "user");
    assert_eq!(parsed.predicate, "name");
    assert_eq!(parsed.object, Value::Str("Alice".into()));
}

#[test]
fn test_invalid_formats() {
    assert!(parse_line("user name Alice").is_err());
    assert!(parse_line("user | name").is_err());
    assert!(parse_line("").is_err());
    assert!(parse_line("   ").is_err());
}

#[test]
fn test_pipe_in_object() {
    let input = "config | value | key=val|other=test";
    let parsed = parse_line(input).unwrap();
    assert_eq!(parsed.object, Value::Str("key=val|other=test".into()));
}

#[test]
fn test_triple_creation() {
    let triple = Triple::new(
        "user".into(),
        "email".into(),
        Value::Str("test@example.com".into()),
    );

    assert_eq!(triple.subject, "user");
    assert_eq!(triple.predicate, "email");
    assert_eq!(triple.object, Value::Str("test@example.com".into()));
}

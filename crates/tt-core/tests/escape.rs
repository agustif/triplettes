use tt_core::{parse_line, to_string, Triple, Value};

/// Tests for escape handling in Triplettes Core
///
/// These tests focus on the escape sequence handling in the parser,
/// which supports the following escape sequences:
/// - `\\` -> backslash
/// - `\|` -> pipe
/// - `\n` -> newline

#[test]
fn test_basic_escapes() {
    // Each of these test cases should be correctly parsed with escape sequences
    let test_cases = [
        (r"user | name | Alice", "user", "name", "Alice"),
        (
            r"user | key | value\|with\|pipes",
            "user",
            "key",
            "value|with|pipes",
        ),
        (
            r"user | path | C:\\Program Files",
            "user",
            "path",
            r"C:\Program Files",
        ),
        (r"user | bio | Line1\nLine2", "user", "bio", "Line1\nLine2"),
    ];

    for (input, expected_s, expected_p, expected_o) in test_cases {
        let triple = parse_line(input).unwrap();
        assert_eq!(triple.subject, expected_s);
        assert_eq!(triple.predicate, expected_p);
        assert_eq!(triple.object, Value::Str(expected_o.into()));
    }
}

#[test]
fn test_invalid_escapes() {
    // Each of these should fail to parse due to invalid escape sequences
    let invalid_cases = [
        r"user | name | Alice\x", // Invalid escape \x
        r"user | name | Alice\",  // Trailing backslash
        r"user | name | Alice\z", // Invalid escape \z
    ];

    for input in invalid_cases {
        assert!(
            parse_line(input).is_err(),
            "Should reject invalid escape in: {}",
            input
        );
    }
}

#[test]
fn test_roundtrip_simple() {
    // Simple triples should maintain identity through parse -> to_string -> parse
    let original = "user | name | Alice";
    let triple = parse_line(original).unwrap();
    let serialized = to_string(&triple);

    // Parse the serialized string again
    let reparsed = parse_line(&serialized).unwrap();

    // Both triples should be identical
    assert_eq!(triple, reparsed);
    assert_eq!(serialized, original);
}

#[test]
fn test_roundtrip_with_escapes() {
    // Create a triple with known values that need escaping
    let subject = "user";
    let predicate = "data";
    let object = "value|with|pipes\nand\nnewlines";

    let triple = Triple::new(
        subject.to_string(),
        predicate.to_string(),
        Value::Str(object.to_string()),
    );

    // Serialize with proper escaping
    let serialized = to_string(&triple);

    // Parse the serialized string again
    let reparsed = parse_line(&serialized).unwrap();

    // Check the values match
    assert_eq!(reparsed.subject, subject);
    assert_eq!(reparsed.predicate, predicate);
    assert_eq!(reparsed.object, Value::Str(object.into()));
}

#[test]
fn test_empty_values() {
    // Subject and predicate with empty values
    let input1 = " | predicate | object";
    let input2 = "subject |  | object";

    // Object can be empty (depending on implementation)
    let input3 = "subject | predicate | ";

    // Test that empty triples are handled consistently
    // Our implementation currently rejects all of these cases
    if parse_line(input1).is_err() {
        // If we reject empty subjects, we should reject empty predicates too
        assert!(parse_line(input2).is_err());
        // Our current implementation also rejects empty objects
        assert!(parse_line(input3).is_err());
    } else {
        // If we accept empty subjects, verify what we produce
        assert_eq!(parse_line(input1).unwrap().subject, "");
        // Check consistency with the other cases
        let result = parse_line(input3);
        if result.is_ok() {
            assert_eq!(result.unwrap().object, Value::Str("".into()));
        }
    }
}

#[test]
fn test_newlines_in_values() {
    let input = r"note | content | This is line 1.\nThis is line 2.\nThis is line 3.";
    let triple = parse_line(input).unwrap();

    assert_eq!(triple.subject, "note");
    assert_eq!(triple.predicate, "content");
    assert_eq!(
        triple.object,
        Value::Str("This is line 1.\nThis is line 2.\nThis is line 3.".into())
    );
}

#[test]
fn test_multiple_escapes() {
    let input = r"config | path | C:\\Program Files\\App\\config\|main.ini";
    let triple = parse_line(input).unwrap();

    assert_eq!(triple.subject, "config");
    assert_eq!(triple.predicate, "path");
    assert_eq!(
        triple.object,
        Value::Str(r"C:\Program Files\App\config|main.ini".into())
    );
}

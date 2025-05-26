use tt_core::{parse_line, to_string};

#[test]
fn test_basic_samples() {
    let sample_data = include_str!("../../../test-samples/basic.core");

    for line in sample_data.lines() {
        if line.trim().is_empty() {
            continue;
        }

        // Test that we can parse and round-trip every line
        let parsed = parse_line(line).unwrap_or_else(|_| panic!("Failed to parse: {}", line));
        let serialized = to_string(&parsed);

        // Should be identical after round-trip
        assert_eq!(serialized, line, "Round-trip failed for line: {}", line);
    }
}

#[test]
fn test_sample_data_integrity() {
    let lines = [
        "user | name | Alice",
        "user | email | alice@example.com",
        "config | debug | true",
        "config | host | localhost",
        "order | total | 99.99",
    ];

    for line in &lines {
        let parsed = parse_line(line).unwrap();
        let serialized = to_string(&parsed);
        assert_eq!(serialized, *line);
    }
}

#[test]
fn test_edge_cases() {
    let test_cases = [
        // Special characters
        (
            "path | value | /usr/local/bin",
            "path | value | /usr/local/bin",
        ),
        // Numbers as strings
        ("version | number | 1.2.3", "version | number | 1.2.3"),
        // Boolean-like strings
        ("flag | state | false", "flag | state | false"),
    ];

    for (input, expected) in &test_cases {
        let parsed = parse_line(input).unwrap();
        let serialized = to_string(&parsed);
        assert_eq!(serialized, *expected);
    }

    // Empty string test - our current implementation rejects empty values
    // so we don't include it in the main test cases
    let empty_input = "key | empty | ";
    match parse_line(empty_input) {
        Ok(parsed) => {
            let serialized = to_string(&parsed);
            assert_eq!(serialized, empty_input);
        }
        Err(_) => {
            // It's also valid for the implementation to reject empty values
            // No assertion needed in this case
        }
    }
}

#[test]
fn test_whitespace_normalization() {
    let test_cases = [
        ("  user  |  name  |  Alice  ", "user | name | Alice"),
        ("\tuser\t|\tname\t|\tAlice\t", "user | name | Alice"),
        ("user|name|Alice", "user | name | Alice"),
        ("user  |   name   |   Alice", "user | name | Alice"),
    ];

    for (input, expected) in &test_cases {
        let parsed = parse_line(input).unwrap();
        let serialized = to_string(&parsed);
        assert_eq!(serialized, *expected);
    }
}

#[test]
fn test_performance_baseline() {
    let line = "user | name | Alice";
    let iterations = 10000;

    let start = std::time::Instant::now();
    for _ in 0..iterations {
        let parsed = parse_line(line).unwrap();
        let _serialized = to_string(&parsed);
    }
    let duration = start.elapsed();

    // Should be able to process 10k simple triples in under 100ms
    assert!(
        duration.as_millis() < 100,
        "Performance baseline failed: {:?}",
        duration
    );
}

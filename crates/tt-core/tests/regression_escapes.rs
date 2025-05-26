use tt_core::{parse_line, to_string, triple, Triple, Value};

#[test]
fn windows_path_escape_regression() {
    // Test case with the specific Windows path that caused issues
    let input = r"file | path | C:\\windows\|system32";
    
    // 1. Test that the input can be parsed correctly
    let parsed = parse_line(input).expect("Should parse Windows path with escaped pipe");
    
    // 2. Verify components are correct
    assert_eq!(parsed.subject, "file");
    assert_eq!(parsed.predicate, "path");
    assert_eq!(parsed.object, Value::Str(r"C:\windows|system32".to_string()));
    
    // 3. Test round-trip serialization and parsing
    let serialized = to_string(&parsed);
    let reparsed = parse_line(&serialized).expect("Round-trip should succeed");
    assert_eq!(parsed, reparsed);
    
    // 4. More complex test cases with mixed escapes
    let complex_cases = [
        r"file | path | C:\\Program Files\\App\|Data",
        r"file | path | \\\\server\share\file.txt",
        r"file | path | C:\Users\name\file.txt",
        r"config | value | Setting with \| inside it",
        r"data | key | Value with \\ and \| mixed",
    ];
    
    for case in complex_cases {
        let triple = parse_line(case).unwrap_or_else(|_| panic!("Should parse: {}", case));
        let round_trip = to_string(&triple);
        let reparsed = parse_line(&round_trip).unwrap_or_else(|_| panic!("Round-trip failed for: {}", case));
        assert_eq!(triple, reparsed, "Round-trip equality failed for: {}", case);
    }
}

#[test]
fn escape_mixed_regression() {
    // Test case that mixes multiple types of escapes
    let triple = triple!(
        "subj",
        "pred",
        r"C:\path\with\backslashes and \| escaped pipes \n and newlines".to_string()
    );
    
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).expect("Mixed escapes should parse correctly");
    assert_eq!(triple, parsed);
}

#[test]
fn trailing_backslash_regression() {
    // Test cases with trailing backslashes that might cause issues
    let cases = [
        r"file | type | txt\",
        r"file | path | C:\path\to\dir\",
        r"file | desc | Ends with backslash \",
    ];
    
    for case in cases {
        // These should error cleanly rather than crashing
        match parse_line(case) {
            Ok(_) => panic!("Should not parse invalid escape sequence: {}", case),
            Err(_) => {}, // Expected error
        }
    }
    
    // But these should work (doubled backslashes)
    let valid_case = r"file | path | C:\\path\\to\\dir\\";
    let triple = parse_line(valid_case).expect("Valid doubled backslashes should parse");
    let serialized = to_string(&triple);
    let parsed = parse_line(&serialized).expect("Round-trip should succeed");
    assert_eq!(triple, parsed);
}
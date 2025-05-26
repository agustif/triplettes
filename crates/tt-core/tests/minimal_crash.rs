//! Minimal test to isolate SIGABRT crash

use tt_core::{parse_line, to_string, triple, Triple, Value};

#[test]
fn test_escape_handling() {
    // Test with Windows path - used to fail with invalid escape sequence
    let input = r"file | path | C:\Windows\system32";
    match parse_line(input) {
        Ok(triple) => {
            println!("Parsed successfully: {:?}", triple);
            
            // Test round-trip 
            let serialized = to_string(&triple);
            println!("Serialized: {}", serialized);
            
            match parse_line(&serialized) {
                Ok(reparsed) => {
                    println!("Reparsed successfully: {:?}", reparsed);
                    assert_eq!(triple, reparsed, "Round-trip failed");
                },
                Err(e) => panic!("Failed to reparse: {:?}", e),
            }
        },
        Err(e) => println!("Parse error (expected for raw backslash): {:?}", e),
    }
    
    // Create a triple with a proper double-escaped backslash
    let windows_path = Triple::new(
        "file".to_string(),
        "path".to_string(),
        Value::Str(r"C:\Windows\system32".to_string())
    );
    
    // Serialize and check output
    let serialized = to_string(&windows_path);
    println!("Serialized Windows path: {}", serialized);
    
    // Parse it back
    let parsed = parse_line(&serialized).expect("Should parse valid Windows path");
    assert_eq!(windows_path, parsed, "Windows path round-trip failed");
}

#[test]
fn test_minimal_escape() {
    // Simple escape sequences that should work
    let test_cases = [
        r"a | b | \|",          // Escaped pipe
        r"a | b | \\",          // Escaped backslash
        r"a | b | \n",          // Escaped newline
        r"a | b | text with \| pipe",
        r"a | b | text with \\ backslash",
        r"a | b | text with \n newline",
    ];
    
    for case in test_cases {
        match parse_line(case) {
            Ok(triple) => {
                println!("Parsed case: {:?}", case);
                let serialized = to_string(&triple);
                let reparsed = parse_line(&serialized).unwrap();
                assert_eq!(triple, reparsed, "Failed round-trip for: {}", case);
            },
            Err(e) => panic!("Failed to parse valid case {}: {:?}", case, e),
        }
    }
}
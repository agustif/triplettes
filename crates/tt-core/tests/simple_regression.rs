use tt_core::{parse_line, to_string, Triple, Value};

/// Simple regression test for the exact issue found by the fuzzer
#[test]
fn test_fuzzer_carriage_return_issue() {
    // Create a triple with the exact problematic string from the fuzzer
    let original_triple = Triple::new(
        "p".to_string(),
        "l \nse".to_string(),
        Value::Str("t)\0(1e[*\r".to_string()),
    );
    
    // Serialize the triple
    let serialized = to_string(&original_triple);
    
    // Print debug info
    println!("Original triple: {:?}", original_triple);
    println!("Serialized: {:?}", serialized);
    
    // Parse it back
    let parsed_triple = parse_line(&serialized).unwrap();
    
    // Print the result
    println!("Parsed triple: {:?}", parsed_triple);
    
    // Check if the object strings match byte-by-byte
    if let Value::Str(original_str) = &original_triple.object {
        if let Value::Str(parsed_str) = &parsed_triple.object {
            // Convert to bytes for precise comparison
            let original_bytes = original_str.as_bytes();
            let parsed_bytes = parsed_str.as_bytes();
            
            println!("Original bytes: {:?}", original_bytes);
            println!("Parsed bytes: {:?}", parsed_bytes);
            
            assert_eq!(original_bytes, parsed_bytes, 
                "Object strings differ when compared byte-by-byte");
        } else {
            panic!("Parsed object is not a string");
        }
    } else {
        panic!("Original object is not a string");
    }
    
    // Final verification that the entire triple is preserved
    assert_eq!(original_triple, parsed_triple, 
        "Triples should be identical after roundtrip");
}
use tt_core::{parse_line, to_string, Triple, Value};

fn main() {
    println!("=== Debugging Whitespace Issue ===");
    
    // Test case that's failing: "a " (string with trailing space)
    let original_str = "a ";
    println!("Original string: {:?}", original_str);
    println!("Original length: {}", original_str.len());
    
    // Create a triple with this string as object
    let triple = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str(original_str.to_string()),
    );
    
    println!("\nTriple created:");
    println!("  subject: {:?}", triple.subject);
    println!("  predicate: {:?}", triple.predicate);
    println!("  object: {:?}", triple.object);
    
    // Serialize the triple
    let serialized = to_string(&triple);
    println!("\nSerialized: {:?}", serialized);
    println!("Serialized length: {}", serialized.len());
    
    // Parse it back
    match parse_line(&serialized) {
        Ok(parsed) => {
            println!("\nParsed successfully:");
            println!("  subject: {:?}", parsed.subject);
            println!("  predicate: {:?}", parsed.predicate);
            println!("  object: {:?}", parsed.object);
            
            if let Value::Str(parsed_str) = &parsed.object {
                println!("\nComparison:");
                println!("  Original: {:?} (len: {})", original_str, original_str.len());
                println!("  Parsed:   {:?} (len: {})", parsed_str, parsed_str.len());
                println!("  Equal: {}", original_str == parsed_str);
                
                // Check each character
                println!("\nCharacter-by-character:");
                for (i, (orig, parsed)) in original_str.chars().zip(parsed_str.chars()).enumerate() {
                    println!("  [{}]: {:?} vs {:?}", i, orig, parsed);
                }
                
                if original_str.len() != parsed_str.len() {
                    println!("  Length difference detected!");
                    if original_str.len() > parsed_str.len() {
                        println!("  Missing characters from parsed string");
                    } else {
                        println!("  Extra characters in parsed string");
                    }
                }
            }
        }
        Err(e) => {
            println!("\nParse failed: {:?}", e);
        }
    }
    
    // Test edge case: whitespace-only string
    println!("\n=== Testing whitespace-only string ===");
    let whitespace_str = "   ";
    let triple2 = Triple::new(
        "subject".to_string(),
        "predicate".to_string(),
        Value::Str(whitespace_str.to_string()),
    );
    
    let serialized2 = to_string(&triple2);
    println!("Whitespace-only serialized: {:?}", serialized2);
    
    match parse_line(&serialized2) {
        Ok(parsed2) => {
            if let Value::Str(parsed_str2) = &parsed2.object {
                println!("Whitespace-only parsed: {:?} (len: {})", parsed_str2, parsed_str2.len());
            }
        }
        Err(e) => {
            println!("Whitespace-only parse failed: {:?}", e);
        }
    }
}
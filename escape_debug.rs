use tt_core::{parse_line, to_string, Triple, Value};

fn main() {
    println!("=== Escape Debug Test ===");
    
    // Test case 1: The failing input from proptest
    let input_str = "\\|";  // This is \| in actual content
    println!("1. Original string: {:?}", input_str);
    println!("   Actual content: {}", input_str);
    
    let triple = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(input_str.to_string()));
    println!("2. Created triple: {:?}", triple);
    
    let serialized = to_string(&triple);
    println!("3. Serialized: {:?}", serialized);
    println!("   Actual content: {}", serialized);
    
    match parse_line(&serialized) {
        Ok(parsed) => {
            println!("4. Parsed successfully: {:?}", parsed);
            if let Value::Str(parsed_str) = &parsed.object {
                println!("   Parsed object string: {:?}", parsed_str);
                println!("   Expected: {:?}", input_str);
                println!("   Match: {}", parsed_str == input_str);
            }
        },
        Err(e) => {
            println!("4. Parse failed: {:?}", e);
        }
    }
    
    println!();
    
    // Test case 2: What should actually happen for round-trip
    let literal_pipe = "|";  // This is a literal pipe
    println!("=== Test with literal pipe ===");
    println!("1. Original string: {:?}", literal_pipe);
    
    let triple2 = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(literal_pipe.to_string()));
    let serialized2 = to_string(&triple2);
    println!("2. Serialized: {:?}", serialized2);
    
    match parse_line(&serialized2) {
        Ok(parsed2) => {
            println!("3. Parsed: {:?}", parsed2);
            if let Value::Str(parsed_str) = &parsed2.object {
                println!("   Match: {}", parsed_str == literal_pipe);
            }
        },
        Err(e) => {
            println!("3. Parse failed: {:?}", e);
        }
    }
    
    println!();
    
    // Test case 3: What about escaped backslash + pipe?
    let escaped_backslash_pipe = "\\\\|";  // This is \\| in actual content  
    println!("=== Test with escaped backslash + pipe ===");
    println!("1. Original string: {:?}", escaped_backslash_pipe);
    println!("   Actual content: {}", escaped_backslash_pipe);
    
    let triple3 = Triple::new("subject".to_string(), "predicate".to_string(), Value::Str(escaped_backslash_pipe.to_string()));
    let serialized3 = to_string(&triple3);
    println!("2. Serialized: {:?}", serialized3);
    
    match parse_line(&serialized3) {
        Ok(parsed3) => {
            println!("3. Parsed: {:?}", parsed3);
            if let Value::Str(parsed_str) = &parsed3.object {
                println!("   Expected: {:?}", escaped_backslash_pipe);
                println!("   Match: {}", parsed_str == escaped_backslash_pipe);
            }
        },
        Err(e) => {
            println!("3. Parse failed: {:?}", e);
        }
    }
}
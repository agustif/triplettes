use tt_core::parse::unescape::{unescape, escape};

fn main() {
    println!("=== Testing escape/unescape behavior ===");
    
    // What should happen with a Windows path?
    let path = r"C:\Program Files";
    println!("Original path: {:?}", path);
    
    // If someone puts this in a triple object, it should get escaped during serialization
    let escaped = escape(path);
    println!("Escaped: {:?}", escaped);
    
    // And then unescaped during parsing
    match unescape(&escaped) {
        Ok(unescaped) => {
            println!("Unescaped: {:?}", unescaped);
            println!("Round-trip success: {}", unescaped == path);
        },
        Err(e) => {
            println!("Unescape failed: {:?}", e);
        }
    }
    
    // What about the test case?
    let test_input = r"C:\Program Files";
    println!("\n=== Direct unescape test ===");
    println!("Test input: {:?}", test_input);
    match unescape(test_input) {
        Ok(result) => println!("Result: {:?}", result),
        Err(e) => println!("Error: {:?}", e),
    }
    
    // Test what the failing test is actually doing
    println!("\n=== Failing test case ===");
    let failing_input = r"C:\\Program Files";  // This is what r"C:\\Program Files" becomes
    println!("Failing input: {:?}", failing_input);
    match unescape(failing_input) {
        Ok(result) => println!("Result: {:?}", result),
        Err(e) => println!("Error: {:?}", e),
    }
}
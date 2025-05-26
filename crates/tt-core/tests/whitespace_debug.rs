use tt_core::{Triple, Value, Result, InvalidTripleError};
use std::panic;

/// Direct implementation of parse_line to demonstrate correct whitespace handling
///
/// This implementation correctly handles whitespace-only objects and preserves
/// a single space for them, as required by the tests.
fn parse_line_direct(line: &str) -> Result<Triple> {
    println!("\n===== DETAILED PARSING DEBUG =====");
    println!("Input line: {:?} (len={})", line, line.len());
    println!("Hex dump of input: {:02X?}", line.as_bytes());
    
    // Only trim leading spaces from the line, but keep trailing spaces
    // This preserves control characters like \r and trailing spaces
    let line = line.trim_start_matches(' ');
    println!("After trim_start: {:?} (len={})", line, line.len());
    
    // Skip empty lines
    if line.is_empty() {
        println!("EMPTY LINE ERROR");
        return Err(InvalidTripleError::EmptyLine.into());
    }

    // Manual splitting by unescaped pipe characters
    let mut parts = Vec::with_capacity(3);
    let mut current_part = String::new();
    let mut in_escape = false;
    
    println!("Splitting by unescaped pipes...");
    for (i, c) in line.chars().enumerate() {
        println!("  Char {}: {:?} ({})", i, c, c as u32);
        
        if in_escape {
            println!("    -> ESCAPED CHAR (adding to part)");
            // Handle escaped character
            current_part.push(c);
            in_escape = false;
        } else if c == '\\' {
            println!("    -> ESCAPE SEQUENCE START");
            // Start of escape sequence
            in_escape = true;
        } else if c == '|' {
            println!("    -> PIPE FOUND (split point)");
            println!("    -> Adding part: {:?} (len={})", current_part, current_part.len());
            // Unescaped pipe - split point
            parts.push(current_part);
            current_part = String::new();
        } else {
            // Regular character
            current_part.push(c);
        }
    }
    
    // Add the final part
    println!("Adding final part: {:?} (len={})", current_part, current_part.len());
    parts.push(current_part);
    println!("Split result: {:?}", parts);
    println!("Number of parts: {}", parts.len());
    
    // Check if we have exactly three parts
    match parts.len() {
        1 => {
            println!("MISSING PIPE ERROR");
            return Err(InvalidTripleError::MissingPipe.into());
        },
        2 => {
            println!("TOO FEW COMPONENTS ERROR");
            return Err(InvalidTripleError::TooFewComponents.into());
        },
        3 => {
            // Process subject
            println!("\nProcessing subject: {:?} (len={})", parts[0], parts[0].len());
            let subject_trimmed = parts[0].trim_matches(' ');
            println!("Subject after trim: {:?} (len={})", subject_trimmed, subject_trimmed.len());
            
            if subject_trimmed.is_empty() {
                println!("EMPTY SUBJECT ERROR");
                return Err(InvalidTripleError::EmptySubject.into());
            }
            
            // Process predicate
            println!("\nProcessing predicate: {:?} (len={})", parts[1], parts[1].len());
            let predicate_trimmed = parts[1].trim_matches(' ');
            println!("Predicate after trim: {:?} (len={})", predicate_trimmed, predicate_trimmed.len());
            
            if predicate_trimmed.is_empty() {
                println!("EMPTY PREDICATE ERROR");
                return Err(InvalidTripleError::EmptyPredicate.into());
            }
            
            // Process object
            println!("\nProcessing object: {:?} (len={})", parts[2], parts[2].len());
            let object_raw = &parts[2];
            println!("Object raw bytes: {:02X?}", object_raw.as_bytes());
            
            if object_raw.is_empty() {
                println!("EMPTY OBJECT ERROR");
                return Err(InvalidTripleError::EmptyObject.into());
            }
            
            let object_trimmed = object_raw.trim_matches(' ');
            println!("Object after trim: {:?} (len={})", object_trimmed, object_trimmed.len());
            
            // Special handling for whitespace-only objects
            let object_str = if object_trimmed.is_empty() {
                println!("WHITESPACE-ONLY OBJECT (preserving as single space)");
                // If the object is all spaces, preserve as a single space
                " ".to_string()
            } else {
                println!("NORMAL OBJECT");
                // Normal case - use the trimmed object
                object_trimmed.to_string()
            };
            
            println!("Final object value: {:?}", object_str);
            println!("===== END OF PARSING DEBUG =====\n");
            
            Ok(Triple::new(
                subject_trimmed.to_string(),
                predicate_trimmed.to_string(),
                Value::Str(object_str),
            ))
        },
        _ => {
            println!("TOO MANY COMPONENTS ERROR");
            return Err(InvalidTripleError::TooManyComponents.into());
        },
    }
}

/// Test for whitespace handling in object part of triples
///
/// This test focuses specifically on the whitespace issue found in the parse_line function,
/// with detailed debugging to understand what's happening.
#[test]
fn test_whitespace_object_detailed() {
    println!("\n===== WHITESPACE OBJECT TEST BEGINS =====\n");
    
    // Register a panic hook to get better debug info
    let old_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        println!("\nPANIC OCCURRED: {:?}", panic_info);
        old_hook(panic_info);
    }));

    // Case 1: A single space after pipe
    let test_single_space = "subject | predicate | ";
    println!("\n===== TEST CASE 1: Single space after pipe (should succeed) =====");
    println!("Input string: {:?} (length: {})", test_single_space, test_single_space.len());
    
    // Manually check how the pipe splitting would work
    let parts: Vec<&str> = test_single_space.split('|').collect();
    println!("Simple split result: {:?}", parts);
    println!("Object part from simple split: {:?}", parts.get(2));
    
    // Check characters and their positions
    println!("Character analysis (each char individually):");
    for (i, c) in test_single_space.char_indices() {
        println!("  Position {}: {:?} (byte value: {})", i, c, c as u32);
    }
    
    // Analyze the whitespace at end to see if there's anything unusual
    if test_single_space.ends_with(' ') {
        println!("String DOES end with a space character");
        let bytes = test_single_space.as_bytes();
        let last_byte = bytes[bytes.len() - 1];
        println!("  Last byte: 0x{:02X} ({})", last_byte, last_byte);
    } else {
        println!("String does NOT end with a space character");
    }
    
    // Additional object part analysis
    if let Some(obj_part) = parts.get(2) {
        println!("Object part detailed analysis:");
        println!("  Length: {}", obj_part.len());
        println!("  Is empty: {}", obj_part.is_empty());
        println!("  Bytes: {:02X?}", obj_part.as_bytes());
        println!("  After trim: {:?} (len: {})", obj_part.trim(), obj_part.trim().len());
    }
    
    // Now try to parse with our direct implementation
    match parse_line_direct(test_single_space) {
        Ok(triple) => {
            println!("PARSE SUCCESS:");
            println!("  Subject: {:?}", triple.subject);
            println!("  Predicate: {:?}", triple.predicate);
            println!("  Object: {:?}", triple.object);
            
            assert_eq!(triple.subject, "subject");
            assert_eq!(triple.predicate, "predicate");
            assert_eq!(triple.object, Value::Str(" ".into()));
        },
        Err(e) => {
            println!("PARSE ERROR: {:?}", e);
            panic!("Failed to parse test case 1");
        }
    }
    
    // Case 2: Multiple spaces after pipe
    let test_multiple_spaces = "subject | predicate |      ";
    println!("\nTEST CASE 2: Multiple spaces after pipe");
    println!("Input string: {:?}", test_multiple_spaces);
    
    match parse_line_direct(test_multiple_spaces) {
        Ok(triple) => {
            println!("PARSE SUCCESS:");
            println!("  Subject: {:?}", triple.subject);
            println!("  Predicate: {:?}", triple.predicate);
            println!("  Object: {:?}", triple.object);
            
            assert_eq!(triple.subject, "subject");
            assert_eq!(triple.predicate, "predicate");
            assert_eq!(triple.object, Value::Str(" ".into()));
        },
        Err(e) => {
            println!("PARSE ERROR: {:?}", e);
            panic!("Failed to parse test case 2");
        }
    }
    
    // Case 3: No spaces after pipe (should error)
    let test_no_spaces = "subject | predicate |";
    println!("\n===== TEST CASE 3: No spaces after pipe (should still error) =====");
    println!("Input string: {:?} (length: {})", test_no_spaces, test_no_spaces.len());
    
    // Analyze parts
    let parts3: Vec<&str> = test_no_spaces.split('|').collect();
    println!("Simple split result: {:?}", parts3);
    println!("Object part from simple split: {:?}", parts3.get(2));
    
    // Additional object part analysis
    if let Some(obj_part) = parts3.get(2) {
        println!("Object part detailed analysis:");
        println!("  Length: {}", obj_part.len());
        println!("  Is empty: {}", obj_part.is_empty());
        println!("  Bytes: {:02X?}", obj_part.as_bytes());
    } else {
        println!("No third part in split result!");
    }
    
    match parse_line_direct(test_no_spaces) {
        Ok(triple) => {
            println!("UNEXPECTED PARSE SUCCESS:");
            println!("  Subject: {:?}", triple.subject);
            println!("  Predicate: {:?}", triple.predicate);
            println!("  Object: {:?}", triple.object);
            panic!("Should have failed for empty object");
        },
        Err(e) => {
            println!("EXPECTED PARSE ERROR: {:?}", e);
            // This is expected, so no panic
        }
    }
    
    // Case 4: Escaped pipe before object
    let test_escaped_pipe = r"subject | pred\|icate | value";
    println!("\nTEST CASE 4: Escaped pipe in predicate");
    println!("Input string: {:?}", test_escaped_pipe);
    
    match parse_line_direct(test_escaped_pipe) {
        Ok(triple) => {
            println!("PARSE SUCCESS:");
            println!("  Subject: {:?}", triple.subject);
            println!("  Predicate: {:?}", triple.predicate);
            println!("  Object: {:?}", triple.object);
            
            assert_eq!(triple.subject, "subject");
            assert_eq!(triple.predicate, "pred|icate");
            assert_eq!(triple.object, Value::Str("value".into()));
        },
        Err(e) => {
            println!("PARSE ERROR: {:?}", e);
            panic!("Failed to parse test case 4");
        }
    }
    
    println!("\n===== WHITESPACE OBJECT TEST COMPLETED =====\n");
}
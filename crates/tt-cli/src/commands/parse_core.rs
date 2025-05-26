use std::io::{self, BufRead};
use tt_core::{parse_line, to_string};

/// Process parse-core command
///
/// Reads from stdin (or file in the future), parses each line with the Core parser,
/// and prints the parsed triple or error message.
///
/// # Arguments
///
/// * `input` - Input source (currently only stdin, future: file path)
///
/// # Returns
///
/// * `io::Result<()>` - Success or IO error
pub fn execute(_input: &str) -> io::Result<()> {
    // TODO: Support reading from file when input != "-"

    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        match parse_line(&line) {
            Ok(triple) => println!("{}", to_string(&triple)),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_execute() {
        // TODO: Add tests using mock IO
    }
}

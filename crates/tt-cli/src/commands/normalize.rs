use std::io::{self, BufRead};
use tt_core::to_string;
use tt_dsl::{Normalizer, Result as DslResult};

/// Process normalize command
///
/// Reads from stdin (or file in the future), normalizes each line using the DSL normalizer,
/// and prints the normalized triple or error message.
///
/// # Arguments
///
/// * `input` - Input source (currently only stdin, future: file path)
/// * `root` - Root subject for config shorthand
/// * `strict_pipe` - Whether to enforce pipe-only delimiter
///
/// # Returns
///
/// * `io::Result<()>` - Success or IO error
pub fn execute(_input: &str, root: &str, strict_pipe: bool) -> io::Result<()> {
    // TODO: Support reading from file when input != "-"

    // Create normalizer with options
    let mut normalizer = Normalizer::with_options(root, strict_pipe);

    // Process each line
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        match normalize_line(&mut normalizer, &line) {
            Ok(output) => println!("{}", output),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    Ok(())
}

/// Normalize a single line using the DSL normalizer
fn normalize_line(normalizer: &mut Normalizer, line: &str) -> DslResult<String> {
    let triple = normalizer.norm_line(line)?;
    Ok(to_string(&triple))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_line() {
        let mut normalizer = Normalizer::with_root("app.settings");

        // Config shorthand
        let result = normalize_line(&mut normalizer, "host = localhost").unwrap();
        assert_eq!(result, "app.settings | host | localhost");

        // Regular triple
        let result = normalize_line(&mut normalizer, "user | name | Alice").unwrap();
        assert_eq!(result, "user | name | Alice");
    }
}

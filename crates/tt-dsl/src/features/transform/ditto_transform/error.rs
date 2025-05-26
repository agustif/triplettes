//! Error handling for ditto token transformations

use tt_core::Error;

/// Creates an error for ditto token without previous value.
///
/// This error is used when a ditto token is encountered but there is no previous
/// value available to expand it with.
///
/// # Arguments
///
/// * `token_type` - The type of ditto token ("subject" or "predicate")
///
/// # Returns
///
/// * `Error` - A parse error indicating the missing previous value
#[allow(dead_code)]
pub(crate) fn ditto_without_previous_error(_token_type: &str) -> Error {
    // TODO: Use a more specific error type once error granularity is implemented
    Error::ParseError
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ditto_error() {
        // Currently just checking that the function doesn't panic
        let _ = ditto_without_previous_error("subject");
        let _ = ditto_without_previous_error("predicate");
    }
}

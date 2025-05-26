//! Test helper macros
//!
//! This module contains macros to simplify writing tests.

/// Asserts that a string parses into the expected triple components
///
/// # Examples
///
/// ```
/// use tt_core::assert_parse_ok;
///
/// fn test_parsing() {
///     assert_parse_ok!("user | name | Alice", "user", "name", "Alice");
/// }
/// ```
#[cfg(test)]
#[macro_export]
macro_rules! assert_parse_ok {
    ($input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = $crate::parse_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, $crate::Value::Str($object.into()));
    };
}

/// Asserts that a string fails to parse
///
/// # Examples
///
/// ```
/// use tt_core::assert_parse_err;
///
/// fn test_parsing_errors() {
///     assert_parse_err!("invalid | missing_part");
/// }
/// ```
#[cfg(test)]
#[macro_export]
macro_rules! assert_parse_err {
    ($input:expr) => {
        assert!($crate::parse_line($input).is_err());
    };
}

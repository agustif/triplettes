//! Test helper macros for DSL
//!
//! This module contains macros to simplify writing tests for DSL normalization.

/// Asserts that a DSL line normalizes to the expected triple components
///
/// # Examples
///
/// ```
/// use tt_dsl::{Normalizer, assert_norm_ok};
///
/// fn test_normalization() {
///     let mut normalizer = Normalizer::with_root("config");
///     assert_norm_ok!(normalizer, "host = localhost", "config", "host", "localhost");
/// }
/// ```
#[cfg(test)]
#[macro_export]
macro_rules! assert_norm_ok {
    ($normalizer:expr, $input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = $normalizer.norm_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, tt_core::Value::Str($object.into()));
    };
}

/// Asserts that DSL normalization fails
///
/// # Examples
///
/// ```
/// use tt_dsl::{Normalizer, assert_norm_err};
///
/// fn test_normalization_errors() {
///     let mut normalizer = Normalizer::with_root("config");
///     assert_norm_err!(normalizer, "invalid input");
/// }
/// ```
#[cfg(test)]
#[macro_export]
macro_rules! assert_norm_err {
    ($normalizer:expr, $input:expr) => {
        assert!($normalizer.norm_line($input).is_err());
    };
}

/// Asserts that shorthand transformation works correctly
///
/// # Examples
///
/// ```
/// use tt_dsl::{Normalizer, assert_shorthand_ok};
///
/// fn test_shorthand() {
///     let mut normalizer = Normalizer::with_root("config");
///     assert_shorthand_ok!(normalizer, "key = value", "config", "key", "value");
/// }
/// ```
#[cfg(test)]
#[macro_export]
macro_rules! assert_shorthand_ok {
    ($normalizer:expr, $input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = $normalizer.norm_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, tt_core::Value::Str($object.into()));
    };
}

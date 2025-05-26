// Test helper macros for tt-dsl

/// Assert that a DSL line normalizes to the expected triple components
#[macro_export]
macro_rules! assert_norm_ok {
    ($normalizer:expr, $input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = $normalizer.norm_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, tt_core::Value::Str($object.into()));
    };
}

/// Assert that DSL normalization fails
#[macro_export]
macro_rules! assert_norm_err {
    ($normalizer:expr, $input:expr) => {
        assert!($normalizer.norm_line($input).is_err());
    };
}

/// Assert that shorthand transformation works correctly
#[macro_export]
macro_rules! assert_shorthand_ok {
    ($normalizer:expr, $input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = $normalizer.norm_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, tt_core::Value::Str($object.into()));
    };
}

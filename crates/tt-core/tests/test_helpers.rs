// Test helper macros for tt-core

/// Assert that a string parses into the expected triple components
#[macro_export]
macro_rules! assert_parse_ok {
    ($input:expr, $subject:expr, $predicate:expr, $object:expr) => {
        let triple = parse_line($input).unwrap();
        assert_eq!(triple.subject, $subject);
        assert_eq!(triple.predicate, $predicate);
        assert_eq!(triple.object, Value::Str($object.into()));
    };
}

/// Assert that a string fails to parse
#[macro_export]
macro_rules! assert_parse_err {
    ($input:expr) => {
        assert!(parse_line($input).is_err());
    };
}

/// Create a Triple with less boilerplate
#[macro_export]
macro_rules! test_triple {
    ($s:expr, $p:expr, $o:expr) => {
        Triple::new($s.into(), $p.into(), Value::Str($o.into()))
    };
}

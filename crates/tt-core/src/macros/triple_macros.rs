//! Triple creation macros
//!
//! This module contains macros for working with Triple objects.

/// Creates a Triple with less boilerplate
///
/// # Examples
///
/// ```
/// # // Define mock types for doctest
/// # #[derive(Debug, PartialEq)]
/// # struct Triple {
/// #     subject: String,
/// #     predicate: String,
/// #     object: Value,
/// # }
/// #
/// # impl Triple {
/// #     fn new(s: String, p: String, o: Value) -> Self {
/// #         Triple { subject: s, predicate: p, object: o }
/// #     }
/// # }
/// #
/// # #[derive(Debug, PartialEq)]
/// # enum Value {
/// #     Str(String),
/// # }
/// #
/// # impl From<&str> for Value {
/// #     fn from(s: &str) -> Self {
/// #         Value::Str(s.to_string())
/// #     }
/// # }
/// #
/// # macro_rules! triple {
/// #     ($s:expr, $p:expr, $o:expr) => {
/// #         Triple::new($s.into(), $p.into(), $o.into())
/// #     };
/// # }
///
/// let t = triple!("user", "name", "Alice");
/// assert_eq!(t.subject, "user");
/// assert_eq!(t.predicate, "name");
/// assert_eq!(t.object, Value::Str("Alice".into()));
/// ```
#[macro_export]
macro_rules! triple {
    ($s:expr, $p:expr, $o:expr) => {
        $crate::Triple::new($s.into(), $p.into(), $o.into())
    };
}

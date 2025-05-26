//! Error handling macros
//!
//! This module contains macros that simplify error handling patterns.

/// Returns an error early from a function.
///
/// # Examples
///
/// ```
/// # use tt_core::{Error, err};
/// #
/// fn might_fail() -> Result<(), Error> {
///     // Some condition that might trigger an error
///     if true {
///         // This will return early with the error
///         err!(Error::InvalidTriple);
///     }
///     Ok(())
/// }
/// # assert!(might_fail().is_err());
/// ```
#[macro_export]
macro_rules! err {
    ($e:expr) => {
        return Err($e)
    };
}

/// Returns a specific error early from a function.
///
/// # Examples
///
/// ```
/// # #[derive(Debug)]
/// # enum Error { InvalidTriple, ParseError }
/// # macro_rules! bail {
/// #    ($err_type:ident) => { return Err(Error::$err_type); }
/// # }
///
/// fn might_fail() -> Result<(), Error> {
///     // Some condition that might trigger an error
///     if true {
///         // This will return early with the specific error type
///         bail!(InvalidTriple);
///     }
///     Ok(())
/// }
/// # assert!(might_fail().is_err());
/// ```
#[macro_export]
macro_rules! bail {
    ($msg:expr) => {
        return Err($crate::Error::ParseError)
    };
    ($err_type:ident) => {
        return Err($crate::Error::$err_type)
    };
    // Support for nested error types with :: syntax (e.g., InvalidTripleError::EmptySubject)
    ($outer:ident :: $inner:ident) => {
        return Err($crate::Error::InvalidTriple($crate::$outer::$inner))
    };
    // Support for nested error types with parentheses (e.g., InvalidTriple(EmptyLine))
    ($outer:ident($inner:ident)) => {
        return Err($crate::$outer::$inner.into())
    };
}

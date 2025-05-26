//! Error types for Triplettes Core
//!
//! This module provides a comprehensive error hierarchy for the Triplettes Core parser,
//! replacing the generic error types with specific, actionable error variants.

use alloc::string::String;
use core::fmt;

/// Main error type for Triplettes Core operations
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Triple parsing errors
    InvalidTriple(InvalidTripleError),
    /// Escape sequence errors
    InvalidEscape(InvalidEscapeError),
    /// Value parsing errors
    ValueError(ValueError),
    /// Generic parse error (for backwards compatibility)
    ParseError,
}

/// Specific errors for invalid triple format
#[derive(Debug, Clone, PartialEq)]
pub enum InvalidTripleError {
    /// Line is empty or contains only whitespace
    EmptyLine,
    /// Missing pipe separator(s)
    MissingPipe,
    /// Too few components (less than 3)
    TooFewComponents,
    /// Too many components (more than 3)
    TooManyComponents,
    /// Empty subject field
    EmptySubject,
    /// Empty predicate field
    EmptyPredicate,
    /// Empty object field
    EmptyObject,
}

/// Specific errors for escape sequence handling
#[derive(Debug, Clone, PartialEq)]
pub enum InvalidEscapeError {
    /// Invalid escape character (not \, |, or n)
    InvalidCharacter(char),
    /// Backslash at end of string with no following character
    TrailingBackslash,
    /// Incomplete escape sequence
    IncompleteSequence,
}

/// Specific errors for value parsing and coercion
#[derive(Debug, Clone, PartialEq)]
pub enum ValueError {
    /// Invalid wrapped type format (e.g., malformed i(42))
    InvalidWrappedType(String),
    /// Unknown wrapper function
    UnknownWrapper(String),
    /// Invalid content within wrapper
    InvalidWrappedContent { wrapper: String, content: String },
    /// Numeric overflow or underflow
    NumericOverflow(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidTriple(e) => write!(f, "invalid triple: {}", e),
            Error::InvalidEscape(e) => write!(f, "invalid escape sequence: {}", e),
            Error::ValueError(e) => write!(f, "value error: {}", e),
            Error::ParseError => write!(f, "parse error"),
        }
    }
}

impl fmt::Display for InvalidTripleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidTripleError::EmptyLine => write!(f, "empty line"),
            InvalidTripleError::MissingPipe => write!(f, "missing pipe separator"),
            InvalidTripleError::TooFewComponents => write!(f, "too few components (expected 3)"),
            InvalidTripleError::TooManyComponents => write!(f, "too many components (expected 3)"),
            InvalidTripleError::EmptySubject => write!(f, "empty subject"),
            InvalidTripleError::EmptyPredicate => write!(f, "empty predicate"),
            InvalidTripleError::EmptyObject => write!(f, "empty object"),
        }
    }
}

impl fmt::Display for InvalidEscapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidEscapeError::InvalidCharacter(c) => {
                write!(f, "invalid escape character '\\{}'", c)
            }
            InvalidEscapeError::TrailingBackslash => {
                write!(f, "trailing backslash at end of string")
            }
            InvalidEscapeError::IncompleteSequence => {
                write!(f, "incomplete escape sequence")
            }
        }
    }
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::InvalidWrappedType(s) => {
                write!(f, "invalid wrapped type format: '{}'", s)
            }
            ValueError::UnknownWrapper(w) => {
                write!(f, "unknown wrapper function: '{}'", w)
            }
            ValueError::InvalidWrappedContent { wrapper, content } => {
                write!(f, "invalid content '{}' for wrapper '{}'", content, wrapper)
            }
            ValueError::NumericOverflow(s) => {
                write!(f, "numeric overflow: '{}'", s)
            }
        }
    }
}

// Conversion traits for easy error creation
impl From<InvalidTripleError> for Error {
    fn from(e: InvalidTripleError) -> Self {
        Error::InvalidTriple(e)
    }
}

impl From<InvalidEscapeError> for Error {
    fn from(e: InvalidEscapeError) -> Self {
        Error::InvalidEscape(e)
    }
}

impl From<ValueError> for Error {
    fn from(e: ValueError) -> Self {
        Error::ValueError(e)
    }
}

#[cfg(feature = "std")]
impl core::error::Error for Error {}

#[cfg(feature = "std")]
impl core::error::Error for InvalidTripleError {}

#[cfg(feature = "std")]
impl core::error::Error for InvalidEscapeError {}

#[cfg(feature = "std")]
impl core::error::Error for ValueError {}

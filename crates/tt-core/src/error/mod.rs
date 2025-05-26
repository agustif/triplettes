//! Error handling module for Triplettes Core
//!
//! This module provides a comprehensive error hierarchy with specific error types
//! for different parsing and validation scenarios.

#[allow(clippy::module_inception)]
mod error;

pub use error::{Error, InvalidEscapeError, InvalidTripleError, ValueError};

// Re-export for convenience
pub type Result<T> = core::result::Result<T, Error>;

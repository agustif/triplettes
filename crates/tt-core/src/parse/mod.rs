// Parse module for Triplettes Core
//
// This module provides functionality for parsing Triplettes lines into Triple objects.

#[allow(clippy::module_inception)]
mod parse;
mod unescape;

pub use parse::parse_line;

// Re-export internal functions for use within the crate
pub(crate) use unescape::unescape;

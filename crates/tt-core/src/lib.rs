#![forbid(unsafe_code)]

extern crate alloc;

// Re-export core types
pub use triple::Triple;
pub use value::{coerce, coerce_enhanced, Value};
pub use write::to_string;

// Re-export parse module items
pub use parse::parse_line;

// Re-export error types
pub use error::{Error, InvalidEscapeError, InvalidTripleError, Result, ValueError};

// Macros first to make them available throughout the crate
#[macro_use]
mod macros;

// Macros are automatically exported to crate root via #[macro_export]
// No need to re-export them here

// Modules
mod error;
mod parse;
mod triple; // This is the Triple type module, not the triple! macro
mod value;
mod write;

// TODO: implement crc module
// #[cfg(feature = "crc")]
// mod crc;

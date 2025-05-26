//! CLI command modules
//!
//! This module contains the various subcommands for the Triplettes CLI,
//! each implemented in its own focused file.

pub mod normalize;
pub mod parse_core;

// Future command modules
// pub mod bench;
// pub mod validate;
// pub mod schema;
// pub mod query;

// Re-exports for main.rs
pub use normalize::execute as execute_normalize;
pub use parse_core::execute as execute_parse_core;

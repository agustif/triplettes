//! Root subject configuration for DSL
//!
//! This module handles configuration for the root subject feature,
//! which allows lines with a single delimiter to be interpreted with
//! an implicit root subject.

use alloc::string::String;

/// Configuration for root subject shorthand feature
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootConfig {
    /// The root subject to use for shorthand notation
    subject: String,
    /// Whether to enforce pipe-only delimiter (rejecting =)
    strict_pipe: bool,
}

impl RootConfig {
    /// Create a new root config with the specified subject and default settings
    pub fn new<S: Into<String>>(subject: S) -> Self {
        Self {
            subject: subject.into(),
            strict_pipe: false,
        }
    }

    /// Create a new root config with custom settings
    pub fn with_options<S: Into<String>>(subject: S, strict_pipe: bool) -> Self {
        Self {
            subject: subject.into(),
            strict_pipe,
        }
    }

    /// Get the root subject
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Check if pipe-only mode is enforced
    pub fn is_strict_pipe(&self) -> bool {
        self.strict_pipe
    }

    /// Update the root subject
    pub fn set_subject<S: Into<String>>(&mut self, subject: S) {
        self.subject = subject.into();
    }

    /// Enable or disable strict pipe mode
    pub fn set_strict_pipe(&mut self, strict: bool) {
        self.strict_pipe = strict;
    }
}

impl Default for RootConfig {
    fn default() -> Self {
        Self::new("config")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = RootConfig::default();
        assert_eq!(config.subject(), "config");
        assert!(!config.is_strict_pipe());
    }

    #[test]
    fn test_custom_config() {
        let config = RootConfig::with_options("app.settings", true);
        assert_eq!(config.subject(), "app.settings");
        assert!(config.is_strict_pipe());
    }

    #[test]
    fn test_update_config() {
        let mut config = RootConfig::default();
        config.set_subject("new.root");
        config.set_strict_pipe(true);

        assert_eq!(config.subject(), "new.root");
        assert!(config.is_strict_pipe());
    }
}

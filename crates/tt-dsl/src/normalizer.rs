//! Triplettes DSL normalizer main module
//!
//! The Normalizer transforms author-mode DSL syntax into stateless Core triples.
//! It applies transformations like ditto tokens and root-subject shorthand.

use crate::features::{
    try_transform_ditto_predicate, try_transform_ditto_subject, try_transform_shorthand, RootConfig,
};
use crate::lists::try_expand_inline_list;
use crate::tuples::{try_expand_predicate_tuple, try_expand_subject_tuple};
use crate::{is_empty_or_comment, trim_ws};
use alloc::string::String;
use tt_core::{Result, Triple};

/// DSL normalizer state for transforming author-mode syntax to Core triples
pub struct Normalizer {
    /// Last subject seen, for ditto token (_) expansion
    last_subject: Option<String>,
    /// Last predicate seen, for ditto token (/) expansion
    last_predicate: Option<String>,
    /// Root configuration for shorthand mode
    root_config: RootConfig,
}

impl Normalizer {
    /// Create a new normalizer with default settings
    ///
    /// Default root subject is "config"
    pub fn new() -> Self {
        Self::with_root("config")
    }

    /// Create a normalizer with a custom root subject
    ///
    /// # Examples
    ///
    /// ```
    /// use tt_dsl::Normalizer;
    ///
    /// let normalizer = Normalizer::with_root("app.settings");
    /// ```
    pub fn with_root<S: Into<String>>(root: S) -> Self {
        Self {
            last_subject: None,
            last_predicate: None,
            root_config: RootConfig::new(root),
        }
    }

    /// Create a normalizer with custom root subject and format settings
    ///
    /// # Examples
    ///
    /// ```
    /// use tt_dsl::Normalizer;
    ///
    /// // Only accept pipe delimiter in config shorthand
    /// let normalizer = Normalizer::with_options("app.settings", true);
    /// ```
    pub fn with_options<S: Into<String>>(root: S, strict_pipe: bool) -> Self {
        Self {
            last_subject: None,
            last_predicate: None,
            root_config: RootConfig::with_options(root, strict_pipe),
        }
    }

    /// Normalize a single DSL line to Core triples
    ///
    /// This applies all DSL transformations:
    /// - Root-subject shorthand (`key | value` → `root | key | value`)
    /// - Ditto tokens: `_` for subject, `/` for predicate
    /// - Tuple expansion: `[a b]` and `p1 p2 | v1 v2`
    /// - Inline lists: `[item1, item2]` → indexed predicates
    ///
    /// # Examples
    ///
    /// ```
    /// use tt_dsl::Normalizer;
    ///
    /// let mut normalizer = Normalizer::with_root("app.settings");
    /// let triple = normalizer.norm_line("host = localhost").unwrap();
    /// assert_eq!(triple.subject, "app.settings");
    /// assert_eq!(triple.predicate, "host");
    /// ```
    pub fn norm_line(&mut self, line: &str) -> Result<Triple> {
        // Skip empty lines and comments
        if is_empty_or_comment!(line) {
            // Return an empty triple or error? For now, use core parser
            // which will likely return an error for these cases
            return tt_core::parse_line(line);
        }

        // Try root-subject shorthand first (key | value or key = value)
        if let Some(triple) = try_transform_shorthand(trim_ws!(line), &self.root_config) {
            // Store values for future ditto expansions
            self.last_subject = Some(triple.subject.clone());
            self.last_predicate = Some(triple.predicate.clone());
            return Ok(triple);
        }

        // Try subject tuple expansion
        if let Some(triples) = try_expand_subject_tuple(trim_ws!(line)) {
            if !triples.is_empty() {
                // Store the last triple's subject/predicate for ditto
                let last = triples.last().unwrap();
                self.last_subject = Some(last.subject.clone());
                self.last_predicate = Some(last.predicate.clone());

                // For now, just return the first triple
                // TODO: Handle multiple triples properly
                return Ok(triples[0].clone());
            }
        }

        // Try predicate tuple expansion
        if let Some(triples) = try_expand_predicate_tuple(trim_ws!(line)) {
            if !triples.is_empty() {
                // Store the last triple's subject/predicate for ditto
                let last = triples.last().unwrap();
                self.last_subject = Some(last.subject.clone());
                self.last_predicate = Some(last.predicate.clone());

                // For now, just return the first triple
                // TODO: Handle multiple triples properly
                return Ok(triples[0].clone());
            }
        }

        // Try inline list expansion
        if let Some(triples) = try_expand_inline_list(trim_ws!(line)) {
            if !triples.is_empty() {
                // Store the last triple's subject/predicate for ditto
                let last = triples.last().unwrap();
                self.last_subject = Some(last.subject.clone());
                self.last_predicate = Some(last.predicate.clone());

                // For now, just return the first triple
                // TODO: Handle multiple triples properly
                return Ok(triples[0].clone());
            }
        }

        // Try ditto token expansion
        let mut current_line = String::from(trim_ws!(line));
        let mut line_changed = false;

        // First try subject ditto expansion
        if let Some(expanded_line) =
            try_transform_ditto_subject(&current_line, self.last_subject.as_ref())
        {
            current_line = expanded_line;
            line_changed = true;
        }

        // Then try predicate ditto expansion on the (possibly already expanded) line
        // Extract subject from the current line for the function signature
        let subject = if let Some(first_pipe) = current_line.find('|') {
            current_line[..first_pipe].trim()
        } else {
            ""
        };

        if let Some(expanded_line) =
            try_transform_ditto_predicate(&current_line, subject, self.last_predicate.as_ref())
        {
            current_line = expanded_line;
            line_changed = true;
        }

        // If any transformation happened, parse the final line
        if line_changed {
            let triple = tt_core::parse_line(&current_line)?;
            // Store values for future ditto expansions
            self.last_subject = Some(triple.subject.clone());
            self.last_predicate = Some(triple.predicate.clone());
            return Ok(triple);
        }

        // Fall back to core parser for regular triples
        let triple = tt_core::parse_line(line)?;

        // Store values for future ditto expansions
        self.last_subject = Some(triple.subject.clone());
        self.last_predicate = Some(triple.predicate.clone());

        Ok(triple)
    }
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalizer_default() {
        let normalizer = Normalizer::default();
        assert_eq!(normalizer.root_config.subject(), "config");
        assert!(!normalizer.root_config.is_strict_pipe());
    }

    #[test]
    fn test_normalizer_with_root() {
        let normalizer = Normalizer::with_root("app.settings");
        assert_eq!(normalizer.root_config.subject(), "app.settings");
        assert!(!normalizer.root_config.is_strict_pipe());
    }

    #[test]
    fn test_normalizer_with_options() {
        let normalizer = Normalizer::with_options("custom.root", true);
        assert_eq!(normalizer.root_config.subject(), "custom.root");
        assert!(normalizer.root_config.is_strict_pipe());
    }

    #[test]
    fn test_ditto_subject_expansion() {
        let mut normalizer = Normalizer::with_root("config");

        // First establish a subject
        let triple1 = normalizer.norm_line("user | name | Alice").unwrap();
        assert_eq!(triple1.subject, "user");
        assert_eq!(triple1.predicate, "name");

        // Now use ditto subject
        let triple2 = normalizer
            .norm_line("_ | email | alice@example.com")
            .unwrap();
        assert_eq!(triple2.subject, "user");
        assert_eq!(triple2.predicate, "email");
        assert_eq!(
            triple2.object,
            tt_core::Value::Str("alice@example.com".into())
        );
    }

    #[test]
    fn test_ditto_predicate_expansion() {
        let mut normalizer = Normalizer::with_root("config");

        // First establish a predicate
        let triple1 = normalizer.norm_line("user | name | Alice").unwrap();
        assert_eq!(triple1.subject, "user");
        assert_eq!(triple1.predicate, "name");

        // Now use ditto predicate
        let triple2 = normalizer.norm_line("person | / | Bob").unwrap();
        assert_eq!(triple2.subject, "person");
        assert_eq!(triple2.predicate, "name");
        assert_eq!(triple2.object, tt_core::Value::Str("Bob".into()));
    }

    #[test]
    fn test_ditto_both_tokens() {
        let mut normalizer = Normalizer::with_root("config");

        // Establish subject and predicate
        let triple1 = normalizer.norm_line("user | name | Alice").unwrap();
        assert_eq!(triple1.subject, "user");
        assert_eq!(triple1.predicate, "name");

        // Use both ditto tokens - subject first, then predicate
        let triple2 = normalizer.norm_line("_ | / | Charlie").unwrap();
        assert_eq!(triple2.subject, "user");
        assert_eq!(triple2.predicate, "name");
        assert_eq!(triple2.object, tt_core::Value::Str("Charlie".into()));
    }

    #[test]
    fn test_ditto_with_config_shorthand() {
        let mut normalizer = Normalizer::with_root("app.settings");

        // First use config shorthand
        let triple1 = normalizer.norm_line("host = localhost").unwrap();
        assert_eq!(triple1.subject, "app.settings");
        assert_eq!(triple1.predicate, "host");

        // Then use ditto subject
        let triple2 = normalizer.norm_line("_ | port | 8080").unwrap();
        assert_eq!(triple2.subject, "app.settings");
        assert_eq!(triple2.predicate, "port");

        // And ditto predicate (should use the last predicate which was "port")
        let triple3 = normalizer.norm_line("server | / | 9090").unwrap();
        assert_eq!(triple3.subject, "server");
        assert_eq!(triple3.predicate, "port");
    }

    #[test]
    fn test_ditto_error_no_previous() {
        let mut normalizer = Normalizer::with_root("config");

        // Trying to use ditto without previous values should work - they're just treated as literal strings
        let result = normalizer.norm_line("_ | name | Alice");
        // The ditto expansion should return None, falling back to core parser
        // Core parser will treat "_" as a literal subject
        assert!(result.is_ok());
        assert_eq!(result.unwrap().subject, "_");

        // Now there is a previous predicate ("name"), so the ditto should expand
        let result = normalizer.norm_line("user | / | Bob");
        // The "/" should expand to "name" (the last predicate)
        assert!(result.is_ok());
        assert_eq!(result.unwrap().predicate, "name");
    }
}

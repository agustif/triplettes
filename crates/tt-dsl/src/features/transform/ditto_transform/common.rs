//! Common utilities for ditto token transformations

/// Checks if a string represents a ditto subject token.
pub(super) fn is_ditto_subject(s: &str) -> bool {
    s.starts_with('_') && (s.len() == 1 || s[1..].trim_start().starts_with('|'))
}

/// Checks if a string represents a ditto predicate token.
pub(super) fn is_ditto_predicate(s: &str) -> bool {
    s == "/" || s == "/ "
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_ditto_subject() {
        assert!(is_ditto_subject("_"));
        assert!(is_ditto_subject("_ | name | Alice"));
        assert!(!is_ditto_subject("user | name | Alice"));
        assert!(!is_ditto_subject("user_name | value | test"));
    }

    #[test]
    fn test_is_ditto_predicate() {
        assert!(is_ditto_predicate("/"));
        assert!(is_ditto_predicate("/ "));
        assert!(!is_ditto_predicate("name"));
        assert!(!is_ditto_predicate("/ name"));
    }
}

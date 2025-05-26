use tt_dsl::Normalizer;

// Import assert_norm_ok! macro from test_helpers
#[macro_use]
mod test_helpers;

#[test]
fn test_pipe_delimiter() {
    let mut normalizer = Normalizer::with_root("app.settings");
    assert_norm_ok!(
        normalizer,
        "host | localhost",
        "app.settings",
        "host",
        "localhost"
    );
}

#[test]
fn test_equals_delimiter() {
    let mut normalizer = Normalizer::with_root("app.settings");
    assert_norm_ok!(normalizer, "port = 8080", "app.settings", "port", "8080");
}

#[test]
fn test_whitespace_handling() {
    let mut normalizer = Normalizer::with_root("config");

    // Extra whitespace around key/value
    assert_norm_ok!(normalizer, "  debug  =  true  ", "config", "debug", "true");

    // Extra whitespace with pipe
    assert_norm_ok!(
        normalizer,
        "  mode  |  production  ",
        "config",
        "mode",
        "production"
    );
}

#[test]
fn test_nested_paths() {
    let mut normalizer = Normalizer::with_root("app.settings");

    // Nested path with pipe
    assert_norm_ok!(
        normalizer,
        "db.host | localhost",
        "app.settings",
        "db.host",
        "localhost"
    );

    // Nested path with equals
    assert_norm_ok!(
        normalizer,
        "db.port = 5432",
        "app.settings",
        "db.port",
        "5432"
    );
}

#[test]
fn test_mixed_with_normal_triples() {
    let mut normalizer = Normalizer::with_root("config");

    // Normal triple
    assert_norm_ok!(normalizer, "user | name | Alice", "user", "name", "Alice");

    // Config shorthand
    assert_norm_ok!(normalizer, "debug = true", "config", "debug", "true");
}

#[test]
fn test_default_root() {
    let mut normalizer = Normalizer::new(); // Default root is "config"
    assert_norm_ok!(normalizer, "version = 1.0", "config", "version", "1.0");
}

#[test]
fn test_ambiguous_not_shorthand() {
    let mut normalizer = Normalizer::with_root("config");

    // This line has both pipe (|) and equals (=) characters
    // It should be parsed as a regular triple (not shorthand)
    // where "key = value" is treated as a single predicate
    let line = "subject | key = value | object";
    let triple = normalizer.norm_line(line).unwrap();

    // Should be parsed as a regular triple, not shorthand
    assert_eq!(triple.subject, "subject");
    assert_eq!(triple.predicate, "key = value");
    assert_eq!(triple.object, tt_core::Value::Str("object".into()));
}

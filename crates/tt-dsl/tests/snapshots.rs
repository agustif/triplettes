use tt_dsl::Normalizer;
use insta::assert_snapshot;

#[test]
fn test_config_shorthand_pipe() {
    let mut normalizer = Normalizer::with_root("app.settings");
    
    let input = vec![
        "host | localhost",
        "port | 8080", 
        "debug | true",
        "timeout | 30.5",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_config_shorthand_equals() {
    let mut normalizer = Normalizer::with_root("database");
    
    let input = vec![
        "host = db.example.com",
        "port = 5432",
        "ssl = true",
        "pool_size = 10",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_ditto_subject_expansion() {
    let mut normalizer = Normalizer::with_root("config");
    
    let input = vec![
        "user | name | Alice",
        "_ | email | alice@example.com",
        "_ | role | admin",
        "_ | active | true",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_ditto_predicate_expansion() {
    let mut normalizer = Normalizer::with_root("config");
    
    let input = vec![
        "user1 | name | Alice",
        "user2 | / | Bob", 
        "user3 | / | Charlie",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_mixed_shorthand_and_triples() {
    let mut normalizer = Normalizer::with_root("app");
    
    let input = vec![
        "host | localhost",
        "port = 8080",
        "user:42 | name | Alice",
        "_ | email | alice@example.com",
        "timeout | 30",
        "user:43 | name | Bob",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_strict_pipe_mode() {
    let mut normalizer = Normalizer::with_options("config", true);
    
    let input = vec![
        "host | localhost",  // Should work
        "port = 8080",       // Should be rejected in strict mode
        "debug | true",      // Should work
    ];
    
    let output = normalize_lines_with_errors(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_empty_and_comment_lines() {
    let mut normalizer = Normalizer::with_root("app");
    
    let input = vec![
        "# Application configuration",
        "",
        "host | localhost",
        "  # Comment with spaces",
        "port | 8080",
        "",
        "# Database settings",
        "db_host = db.local",
    ];
    
    let output = normalize_lines_with_errors(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_complex_nested_config() {
    let mut normalizer = Normalizer::with_root("myapp.production");
    
    let input = vec![
        "server.host = 0.0.0.0",
        "server.port = 443",
        "server.ssl = true",
        "database.primary.host = db1.example.com",
        "database.primary.port = 5432",
        "database.replica.host = db2.example.com", 
        "database.replica.port = 5432",
        "cache.redis.url = redis://cache:6379",
        "logging.level = info",
        "logging.format = json",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_ditto_error_cases() {
    let mut normalizer = Normalizer::with_root("config");
    
    let input = vec![
        "_ | name | Alice",     // Error: no previous subject
        "user | email | alice@example.com",
        "admin | / | Bob",     // Error: no previous predicate with this subject
    ];
    
    let output = normalize_lines_with_errors(&mut normalizer, &input);
    assert_snapshot!(output);
}

#[test]
fn test_escape_sequences_in_values() {
    let mut normalizer = Normalizer::with_root("config");
    
    let input = vec![
        r"message | Hello\nWorld",
        r"path | C:\Program Files\MyApp",
        r"regex | \d+\.\d+",
        r"pipes | value\|with\|pipes",
    ];
    
    let output = normalize_lines(&mut normalizer, &input);
    assert_snapshot!(output);
}

// Helper functions

fn normalize_lines(normalizer: &mut Normalizer, lines: &[&str]) -> String {
    let mut results = Vec::new();
    
    for line in lines {
        match normalizer.norm_line(line) {
            Ok(triple) => {
                results.push(tt_core::to_string(&triple));
            }
            Err(e) => {
                results.push(format!("ERROR: {}", e));
            }
        }
    }
    
    results.join("\n")
}

fn normalize_lines_with_errors(normalizer: &mut Normalizer, lines: &[&str]) -> String {
    let mut results = Vec::new();
    
    for (i, line) in lines.iter().enumerate() {
        let line_trimmed = line.trim();
        
        // Skip empty lines and comments in output but show them for context
        if line_trimmed.is_empty() {
            results.push(format!("L{}: <empty>", i + 1));
            continue;
        }
        
        if line_trimmed.starts_with('#') {
            results.push(format!("L{}: <comment>", i + 1));
            continue;
        }
        
        match normalizer.norm_line(line) {
            Ok(triple) => {
                results.push(format!("L{}: {}", i + 1, tt_core::to_string(&triple)));
            }
            Err(e) => {
                results.push(format!("L{}: ERROR: {}", i + 1, e));
            }
        }
    }
    
    results.join("\n")
}
//! Integration tests for ditto token transformations
//!
//! This module contains tests that verify the integrated behavior
//! of the ditto token transformation system.

use super::*;
use alloc::string::String;

#[test]
fn test_subject_and_predicate_ditto_together() {
    // Set up state
    let last_subject = Some(String::from("user"));
    let last_predicate = Some(String::from("name"));

    // First expand the subject ditto
    let line = "_ | / | Alice";
    let expanded_subject = try_transform_ditto_subject(line, last_subject.as_ref())
        .expect("Subject ditto expansion failed");

    // Then expand the predicate ditto
    let expanded_line =
        try_transform_ditto_predicate(&expanded_subject, "user", last_predicate.as_ref())
            .expect("Predicate ditto expansion failed");

    assert_eq!(expanded_line, "user | name | Alice");
}

#[test]
fn test_subject_only_ditto() {
    let last_subject = Some(String::from("user"));

    let line = "_ | age | 30";
    let expanded = try_transform_ditto_subject(line, last_subject.as_ref())
        .expect("Subject ditto expansion failed");

    assert_eq!(expanded, "user | age | 30");

    // Predicate expansion should not occur
    let result = try_transform_ditto_predicate(&expanded, "user", Some(&String::from("name")));
    assert_eq!(result, None);
}

#[test]
fn test_predicate_only_ditto() {
    let last_predicate = Some(String::from("name"));

    let line = "user | / | Alice";
    let expanded = try_transform_ditto_predicate(line, "user", last_predicate.as_ref())
        .expect("Predicate ditto expansion failed");

    assert_eq!(expanded, "user | name | Alice");

    // Subject expansion should not occur
    let result = try_transform_ditto_subject(&expanded, Some(&String::from("person")));
    assert_eq!(result, None);
}

#[test]
fn test_no_ditto_tokens() {
    let line = "user | name | Alice";

    // Neither expansion should occur
    let subject_result = try_transform_ditto_subject(line, Some(&String::from("person")));
    assert_eq!(subject_result, None);

    let predicate_result = try_transform_ditto_predicate(line, "user", Some(&String::from("age")));
    assert_eq!(predicate_result, None);
}

#[test]
fn test_whitespace_preservation() {
    let last_subject = Some(String::from("user"));
    let last_predicate = Some(String::from("name"));

    // Test with various whitespace patterns
    let line = "  _   |   /   |   Alice  ";

    let expanded_subject = try_transform_ditto_subject(line, last_subject.as_ref())
        .expect("Subject ditto expansion failed");

    // The spacing around the first pipe should be preserved
    assert!(expanded_subject.contains("user   |"));

    let expanded_line =
        try_transform_ditto_predicate(&expanded_subject, "user", last_predicate.as_ref())
            .expect("Predicate ditto expansion failed");

    // The spacing around both pipes should be preserved
    assert!(expanded_line.contains("user   |   name   |   Alice"));
}

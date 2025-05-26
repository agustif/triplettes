use proptest::prelude::*;
use tt_test::gens::identifier;

#[test]
fn test_simple_identifier() {
    // Test with a fixed number of iterations to ensure the generator works
    proptest!(|(id in identifier())| {
        // Simply check that the identifier matches expected format
        assert!(!id.is_empty());
        assert!(id.chars().next().unwrap().is_alphabetic());
        assert!(id.len() <= 31);
    });
    
    // The proptest runs and asserts internally - no need for additional checks
}

#[test]
fn test_manual_identifier_generation() {
    // Manually generate a few values to check
    let strategy = identifier();
    
    // Generate 5 values and verify they meet requirements
    for _ in 0..5 {
        let id = strategy.new_tree(&mut proptest::test_runner::TestRunner::default())
            .expect("Failed to generate value")
            .current();
            
        assert!(!id.is_empty());
        assert!(id.chars().next().unwrap().is_alphabetic());
        assert!(id.len() <= 31);
    }
}
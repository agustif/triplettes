use tt_dsl::Normalizer;
use insta::assert_snapshot;

#[test]
fn test_simple_config_shorthand() {
    let mut normalizer = Normalizer::with_root("config");
    
    let result = normalizer.norm_line("host | localhost").unwrap();
    let output = tt_core::to_string(&result);
    
    assert_snapshot!(output);
}

#[test]
fn test_simple_equals_shorthand() {
    let mut normalizer = Normalizer::with_root("app");
    
    let result = normalizer.norm_line("port = 8080").unwrap();
    let output = tt_core::to_string(&result);
    
    assert_snapshot!(output);
}
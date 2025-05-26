# LLM Token Optimization & Benchmarking Guide

> **Goal**: Minimize token usage for LLM prompts/responses while maximizing generation accuracy  
> **Target**: 25-30% fewer tokens than JSON, >95% generation accuracy  
> **Strategy**: Systematic measurement, regression prevention, prompt optimization

## Overview

Token efficiency directly impacts:
- **API costs**: Fewer tokens = lower costs per request/response
- **Context limits**: More data fits in model context windows
- **Latency**: Fewer tokens = faster generation
- **Model accuracy**: Simpler formats = higher success rates

**Current Targets**:
- **vs JSON**: 25-30% token reduction across GPT-4o, Claude, Gemini
- **vs YAML**: 35-40% token reduction (YAML is very verbose)
- **Generation accuracy**: >95% syntactically valid Triplettes output

## Token Measurement Infrastructure

### 1. Pure Rust Token Counting

```rust
// crates/bench/src/token_bench.rs
use tiktoken_rs::{r50k_base, cl100k_base, o200k_base, CoreBPE};
use std::sync::LazyLock;

pub struct TokenCounter {
    gpt3_encoder: CoreBPE,
    gpt4_encoder: CoreBPE,
    gpt4o_encoder: CoreBPE,
}

impl TokenCounter {
    pub fn new() -> Self {
        Self {
            gpt3_encoder: r50k_base().expect("Failed to load GPT-3 encoder"),
            gpt4_encoder: cl100k_base().expect("Failed to load GPT-4 encoder"),
            gpt4o_encoder: o200k_base().expect("Failed to load GPT-4o encoder"),
        }
    }
    
    pub fn count_tokens(&self, text: &str, model: TokenModel) -> usize {
        let encoder = match model {
            TokenModel::Gpt35Turbo => &self.gpt3_encoder,
            TokenModel::Gpt4 => &self.gpt4_encoder,
            TokenModel::Gpt4o | TokenModel::Gpt4oMini => &self.gpt4o_encoder,
        };
        encoder.encode_with_special_tokens(text).len()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum TokenModel {
    Gpt35Turbo,
    Gpt4,
    Gpt4o,
    Gpt4oMini,
}

static COUNTER: LazyLock<TokenCounter> = LazyLock::new(TokenCounter::new);

pub fn count_tokens(text: &str, model: TokenModel) -> usize {
    COUNTER.count_tokens(text, model)
}
```

### 2. Benchmark Data Sets

```rust
// crates/bench/src/datasets.rs
use std::collections::HashMap;

pub struct Dataset {
    pub name: String,
    pub description: String,
    pub tt_content: String,
    pub json_content: String,
    pub yaml_content: String,
}

pub fn load_datasets() -> Vec<Dataset> {
    vec![
        Dataset {
            name: "tiny".to_string(),
            description: "Small config with 5-10 triples".to_string(),
            tt_content: include_str!("../../bench_data/tiny.tt").to_string(),
            json_content: include_str!("../../bench_data/tiny.json").to_string(),
            yaml_content: include_str!("../../bench_data/tiny.yml").to_string(),
        },
        Dataset {
            name: "config-med".to_string(),
            description: "Medium app config with nested structure".to_string(),
            tt_content: include_str!("../../bench_data/config-med.tt").to_string(),
            json_content: include_str!("../../bench_data/config-med.json").to_string(),
            yaml_content: include_str!("../../bench_data/config-med.yml").to_string(),
        },
        Dataset {
            name: "logs-large".to_string(),
            description: "Large flat log entries (50k entries)".to_string(),
            tt_content: include_str!("../../bench_data/logs-large.tt").to_string(),
            json_content: include_str!("../../bench_data/logs-large.json").to_string(),
            yaml_content: include_str!("../../bench_data/logs-large.yml").to_string(),
        },
        Dataset {
            name: "deep-nest".to_string(),
            description: "Deeply nested object structure".to_string(),
            tt_content: include_str!("../../bench_data/deep-nest.tt").to_string(),
            json_content: include_str!("../../bench_data/deep-nest.json").to_string(),
            yaml_content: include_str!("../../bench_data/deep-nest.yml").to_string(),
        },
    ]
}
```

### 3. Token Analysis CLI

```rust
// crates/bench/src/bin/token_analysis.rs
use bench::{datasets, token_bench::{count_tokens, TokenModel}};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
struct TokenResult {
    dataset: String,
    model: String,
    format: String,
    tokens: usize,
    chars: usize,
    efficiency: f64, // tokens per character
}

#[derive(Serialize)]
struct ComparisonResult {
    dataset: String,
    model: String,
    tt_tokens: usize,
    json_tokens: usize,
    yaml_tokens: usize,
    json_savings_percent: f64,
    yaml_savings_percent: f64,
}

fn main() {
    let datasets = datasets::load_datasets();
    let models = [
        TokenModel::Gpt35Turbo,
        TokenModel::Gpt4,
        TokenModel::Gpt4o,
        TokenModel::Gpt4oMini,
    ];

    let mut results = Vec::new();
    let mut comparisons = Vec::new();

    for dataset in &datasets {
        for model in &models {
            let tt_tokens = count_tokens(&dataset.tt_content, *model);
            let json_tokens = count_tokens(&dataset.json_content, *model);
            let yaml_tokens = count_tokens(&dataset.yaml_content, *model);

            // Individual results
            results.push(TokenResult {
                dataset: dataset.name.clone(),
                model: format!("{:?}", model),
                format: "triplettes".to_string(),
                tokens: tt_tokens,
                chars: dataset.tt_content.len(),
                efficiency: tt_tokens as f64 / dataset.tt_content.len() as f64,
            });

            results.push(TokenResult {
                dataset: dataset.name.clone(),
                model: format!("{:?}", model),
                format: "json".to_string(),
                tokens: json_tokens,
                chars: dataset.json_content.len(),
                efficiency: json_tokens as f64 / dataset.json_content.len() as f64,
            });

            results.push(TokenResult {
                dataset: dataset.name.clone(),
                model: format!("{:?}", model),
                format: "yaml".to_string(),
                tokens: yaml_tokens,
                chars: dataset.yaml_content.len(),
                efficiency: yaml_tokens as f64 / dataset.yaml_content.len() as f64,
            });

            // Comparison analysis
            let json_savings = ((json_tokens as f64 - tt_tokens as f64) / json_tokens as f64) * 100.0;
            let yaml_savings = ((yaml_tokens as f64 - tt_tokens as f64) / yaml_tokens as f64) * 100.0;

            comparisons.push(ComparisonResult {
                dataset: dataset.name.clone(),
                model: format!("{:?}", model),
                tt_tokens,
                json_tokens,
                yaml_tokens,
                json_savings_percent: json_savings,
                yaml_savings_percent: yaml_savings,
            });
        }
    }

    // Output results
    println!("=== TOKEN ANALYSIS RESULTS ===");
    for comp in &comparisons {
        println!(
            "{} | {} | TT: {} | JSON: {} ({:.1}% savings) | YAML: {} ({:.1}% savings)",
            comp.dataset, comp.model, comp.tt_tokens, comp.json_tokens,
            comp.json_savings_percent, comp.yaml_tokens, comp.yaml_savings_percent
        );
    }

    // Save detailed results as JSON
    let results_json = serde_json::to_string_pretty(&results).unwrap();
    std::fs::write("token_results.json", results_json).unwrap();

    let comparisons_json = serde_json::to_string_pretty(&comparisons).unwrap();
    std::fs::write("token_comparisons.json", comparisons_json).unwrap();
}
```

## LLM Generation Accuracy Testing

### 1. Generation Test Framework

```rust
// crates/bench/src/generation_test.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct GenerationTest {
    pub input_json: String,
    pub expected_tt: String,
    pub test_id: String,
    pub complexity: TestComplexity,
}

#[derive(Serialize, Deserialize)]
pub enum TestComplexity {
    Simple,    // 1-5 triples
    Medium,    // 5-20 triples
    Complex,   // 20+ triples
    Nested,    // Deep object nesting
}

pub struct GenerationResult {
    pub test_id: String,
    pub model: String,
    pub generated_tt: String,
    pub is_valid_syntax: bool,
    pub semantic_accuracy: f64, // 0.0-1.0
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
}

pub fn create_test_corpus() -> Vec<GenerationTest> {
    let mut tests = Vec::new();
    
    // Simple config examples
    tests.push(GenerationTest {
        input_json: r#"{"host": "localhost", "port": 8080, "debug": true}"#.to_string(),
        expected_tt: "config | host | localhost\nconfig | port | 8080\nconfig | debug | true".to_string(),
        test_id: "simple_config".to_string(),
        complexity: TestComplexity::Simple,
    });

    // User profile example
    tests.push(GenerationTest {
        input_json: r#"{"user": {"id": 42, "name": "Alice", "email": "alice@example.com", "active": true}}"#.to_string(),
        expected_tt: "user | id | 42\nuser | name | Alice\nuser | email | alice@example.com\nuser | active | true".to_string(),
        test_id: "user_profile".to_string(),
        complexity: TestComplexity::Medium,
    });

    // Add more test cases...
    tests
}

const GENERATION_PROMPT_TEMPLATE: &str = r#"
You will receive a JSON object. Convert it to Triplettes v1.0 Core format.

**Rules:**
1. Each triple is one line: `subject | predicate | object`
2. Use exactly one space around each pipe: ` | `
3. No empty lines or comments
4. Preserve all data from the JSON

**Input JSON:**
```json
{INPUT_JSON}
```

**Triplettes Core format:**
"#;

pub fn generate_prompt(json_input: &str) -> String {
    GENERATION_PROMPT_TEMPLATE.replace("{INPUT_JSON}", json_input)
}
```

### 2. Syntax Validation

```rust
// crates/bench/src/validation.rs
use tt_core::parse_line;

pub fn validate_generated_tt(generated: &str) -> ValidationResult {
    let lines: Vec<&str> = generated.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();

    let mut valid_lines = 0;
    let mut parse_errors = Vec::new();

    for (line_num, line) in lines.iter().enumerate() {
        match parse_line(line) {
            Ok(_) => valid_lines += 1,
            Err(e) => parse_errors.push(ParseError {
                line_number: line_num + 1,
                line_content: line.to_string(),
                error: format!("{}", e),
            }),
        }
    }

    ValidationResult {
        total_lines: lines.len(),
        valid_lines,
        parse_errors,
        syntax_success_rate: if lines.is_empty() { 0.0 } else { 
            valid_lines as f64 / lines.len() as f64 
        },
    }
}

#[derive(Debug)]
pub struct ValidationResult {
    pub total_lines: usize,
    pub valid_lines: usize,
    pub parse_errors: Vec<ParseError>,
    pub syntax_success_rate: f64,
}

#[derive(Debug)]
pub struct ParseError {
    pub line_number: usize,
    pub line_content: String,
    pub error: String,
}
```

### 3. API Integration (Optional, Requires Keys)

```rust
// crates/bench/src/api_test.rs
#[cfg(feature = "api-testing")]
use reqwest;
use serde_json::{json, Value};

pub async fn test_openai_generation(
    api_key: &str,
    model: &str,
    prompt: &str,
) -> Result<GenerationResponse, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    let request_body = json!({
        "model": model,
        "messages": [
            {"role": "user", "content": prompt}
        ],
        "max_tokens": 4096,
        "temperature": 0.0  // Deterministic output
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;

    let response_json: Value = response.json().await?;
    
    Ok(GenerationResponse {
        generated_text: response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        prompt_tokens: response_json["usage"]["prompt_tokens"].as_u64().unwrap_or(0) as usize,
        completion_tokens: response_json["usage"]["completion_tokens"].as_u64().unwrap_or(0) as usize,
    })
}

pub struct GenerationResponse {
    pub generated_text: String,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
}
```

## Cost Analysis & Optimization

### 1. Cost Calculator

```rust
// crates/bench/src/cost_analysis.rs
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ModelPricing {
    pub input_cost_per_1k: f64,   // $/1k tokens
    pub output_cost_per_1k: f64,  // $/1k tokens
}

pub fn get_model_pricing() -> HashMap<String, ModelPricing> {
    let mut pricing = HashMap::new();
    
    // OpenAI pricing (as of 2024)
    pricing.insert("gpt-4o-mini".to_string(), ModelPricing {
        input_cost_per_1k: 0.00015,
        output_cost_per_1k: 0.0006,
    });
    
    pricing.insert("gpt-4o".to_string(), ModelPricing {
        input_cost_per_1k: 0.005,
        output_cost_per_1k: 0.015,
    });
    
    pricing.insert("gpt-3.5-turbo".to_string(), ModelPricing {
        input_cost_per_1k: 0.0005,
        output_cost_per_1k: 0.0015,
    });

    // Anthropic pricing
    pricing.insert("claude-3-haiku".to_string(), ModelPricing {
        input_cost_per_1k: 0.00025,
        output_cost_per_1k: 0.00125,
    });

    pricing.insert("claude-3-sonnet".to_string(), ModelPricing {
        input_cost_per_1k: 0.003,
        output_cost_per_1k: 0.015,
    });

    pricing
}

pub fn calculate_cost_savings(
    tt_tokens: usize,
    json_tokens: usize,
    model: &str,
    requests_per_day: usize,
) -> CostAnalysis {
    let pricing = get_model_pricing();
    let model_pricing = pricing.get(model).cloned().unwrap_or(ModelPricing {
        input_cost_per_1k: 0.001,
        output_cost_per_1k: 0.002,
    });

    let tt_daily_cost = (tt_tokens as f64 / 1000.0) * model_pricing.input_cost_per_1k * requests_per_day as f64;
    let json_daily_cost = (json_tokens as f64 / 1000.0) * model_pricing.input_cost_per_1k * requests_per_day as f64;
    
    let daily_savings = json_daily_cost - tt_daily_cost;
    let yearly_savings = daily_savings * 365.0;

    CostAnalysis {
        tt_daily_cost,
        json_daily_cost,
        daily_savings,
        yearly_savings,
        savings_percentage: (daily_savings / json_daily_cost) * 100.0,
    }
}

#[derive(Debug)]
pub struct CostAnalysis {
    pub tt_daily_cost: f64,
    pub json_daily_cost: f64,
    pub daily_savings: f64,
    pub yearly_savings: f64,
    pub savings_percentage: f64,
}
```

### 2. Regression Detection CI

```yaml
# .github/workflows/token-regression.yml
name: Token Regression Check

on: [pull_request]

jobs:
  token-check:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Setup Rust
      uses: dtolnay/rust-toolchain@stable
    
    - name: Run token analysis
      run: |
        cd crates/bench
        cargo run --bin token_analysis > current_results.txt
    
    - name: Download baseline
      run: |
        curl -H "Authorization: token ${{ secrets.GITHUB_TOKEN }}" \
             -o baseline_results.txt \
             "https://api.github.com/repos/${{ github.repository }}/contents/ci/token_baseline.txt"
    
    - name: Compare results
      run: |
        python3 scripts/compare_tokens.py baseline_results.txt current_results.txt
    
    - name: Check for regression
      run: |
        if [ -f token_regression.txt ]; then
          echo "::error::Token count regression detected:"
          cat token_regression.txt
          exit 1
        fi
```

### 3. Token Optimization Techniques

```rust
// src/optimization.rs
pub struct TokenOptimizer;

impl TokenOptimizer {
    // Remove redundant whitespace
    pub fn minimize_whitespace(input: &str) -> String {
        input.lines()
            .map(|line| {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() == 3 {
                    format!("{}|{}|{}", 
                            parts[0].trim(), 
                            parts[1].trim(), 
                            parts[2].trim())
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    
    // Use shorter predicate names where possible
    pub fn compress_predicates(input: &str) -> String {
        let common_mappings = [
            ("configuration", "cfg"),
            ("application", "app"),
            ("environment", "env"),
            ("development", "dev"),
            ("production", "prod"),
        ];
        
        let mut result = input.to_string();
        for (long, short) in &common_mappings {
            result = result.replace(long, short);
        }
        result
    }
    
    // Prefer numbers over verbose boolean text
    pub fn optimize_values(input: &str) -> String {
        input.replace(" | true", " | 1")
             .replace(" | false", " | 0")
             .replace(" | enabled", " | 1")
             .replace(" | disabled", " | 0")
    }
}
```

## Measurement Targets & Benchmarks

### Expected Token Efficiency by Dataset Type

| Dataset Type | vs JSON Savings | vs YAML Savings | Notes |
|-------------|----------------|------------------|-------|
| **Flat configs** | 28-32% | 38-42% | Simple key-value pairs |
| **Log entries** | 22-28% | 35-40% | Repetitive structure |
| **Nested objects** | 15-25% | 30-38% | Complex hierarchy |
| **Mixed content** | 20-30% | 32-40% | Varied data types |

### Generation Accuracy by Model

| Model | Expected Accuracy | Common Errors | Optimization Notes |
|-------|------------------|---------------|-------------------|
| **GPT-4o** | >95% | Pipe spacing | Very reliable |
| **GPT-4o-mini** | >92% | Escaping | Good, cost-effective |
| **Claude 3.5** | >94% | Object nesting | Excellent understanding |
| **Gemini Pro** | >90% | Complex structures | Improving rapidly |

### Cost Savings Examples

```
Example: 10,000 API calls/day with medium config data

GPT-4o-mini:
- JSON: 245 tokens avg → $1.47/day
- Triplettes: 180 tokens avg → $1.08/day  
- Savings: $0.39/day = $142/year (26% reduction)

GPT-4o:
- JSON: 245 tokens avg → $12.25/day
- Triplettes: 180 tokens avg → $9.00/day
- Savings: $3.25/day = $1,186/year (27% reduction)
```

## CI Integration & Monitoring

```bash
# Run token analysis locally
cargo run --bin token_analysis

# Generate cost projections  
cargo run --bin cost_projections --requests-per-day 10000

# Test generation accuracy (requires API key)
OPENAI_API_KEY=sk-... cargo run --bin generation_test --model gpt-4o-mini

# Continuous monitoring
cargo test token_regression_test
```

This comprehensive approach ensures Triplettes maintains its token efficiency advantage while providing clear measurement and optimization strategies.
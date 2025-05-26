use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::fs;
use tiktoken_rs::cl100k_base;

fn load_test_data() -> (String, String, String) {
    let tt_content = fs::read_to_string("bench_data/tiny.tt")
        .expect("Failed to load tiny.tt");
    let json_content = fs::read_to_string("bench_data/tiny.json")
        .expect("Failed to load tiny.json");
    let yaml_content = fs::read_to_string("bench_data/tiny.yml")
        .expect("Failed to load tiny.yml");
    
    (tt_content, json_content, yaml_content)
}

#[allow(dead_code)]
fn create_large_dataset(base_content: &str, multiplier: usize) -> String {
    (0..multiplier)
        .map(|i| base_content.replace("config", &format!("config{}", i)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn create_config_datasets() -> (String, String, String) {
    let config_tt = r#"@triplettes 1.0

database | host | localhost
database | port | 5432
database | name | myapp_prod
database | user | app_user
database | password | ${DB_PASSWORD}
database | pool_size | 20
database | timeout | 30.0

redis | host | cache.example.com
redis | port | 6379
redis | db | 0
redis | ttl | 3600

logging | level | info
logging | format | json
logging | output | /var/log/app.log
logging | rotation | daily
logging | max_size | 100MB

features | auth_enabled | true
features | metrics_enabled | true
features | debug_mode | false
features | rate_limiting | true
features | cache_enabled | true"#;

    let config_json = r#"{
  "database": {
    "host": "localhost",
    "port": 5432,
    "name": "myapp_prod",
    "user": "app_user",
    "password": "${DB_PASSWORD}",
    "pool_size": 20,
    "timeout": 30.0
  },
  "redis": {
    "host": "cache.example.com",
    "port": 6379,
    "db": 0,
    "ttl": 3600
  },
  "logging": {
    "level": "info",
    "format": "json",
    "output": "/var/log/app.log",
    "rotation": "daily",
    "max_size": "100MB"
  },
  "features": {
    "auth_enabled": true,
    "metrics_enabled": true,
    "debug_mode": false,
    "rate_limiting": true,
    "cache_enabled": true
  }
}"#;

    let config_yaml = r#"database:
  host: localhost
  port: 5432
  name: myapp_prod
  user: app_user
  password: ${DB_PASSWORD}
  pool_size: 20
  timeout: 30.0

redis:
  host: cache.example.com
  port: 6379
  db: 0
  ttl: 3600

logging:
  level: info
  format: json
  output: /var/log/app.log
  rotation: daily
  max_size: 100MB

features:
  auth_enabled: true
  metrics_enabled: true
  debug_mode: false
  rate_limiting: true
  cache_enabled: true"#;

    (config_tt.to_string(), config_json.to_string(), config_yaml.to_string())
}

fn create_log_datasets() -> (String, String, String) {
    let logs_tt = (0..50)
        .map(|i| format!(
            r#"log{0} | timestamp | 2024-01-01T12:00:{1:02}Z
log{0} | level | info
log{0} | service | user-api
log{0} | method | POST
log{0} | path | /api/users/create
log{0} | status | 201
log{0} | duration_ms | {2}
log{0} | user_id | user_{3}
log{0} | request_id | req_{3}_{4}"#,
            i, i % 60, 15 + (i * 3) % 100, i % 1000, i % 10000
        ))
        .collect::<Vec<_>>()
        .join("\n");

    let logs_json = format!("[{}]", (0..50)
        .map(|i| format!(
            r#"{{"timestamp": "2024-01-01T12:00:{:02}Z", "level": "info", "service": "user-api", "method": "POST", "path": "/api/users/create", "status": 201, "duration_ms": {}, "user_id": "user_{}", "request_id": "req_{}_{}", "id": "log{}"}}"#,
            i % 60, 15 + (i * 3) % 100, i % 1000, i, i % 10000, i
        ))
        .collect::<Vec<_>>()
        .join(","));

    let logs_yaml = (0..50)
        .map(|i| format!(
            r#"id: log{}
timestamp: 2024-01-01T12:00:{:02}Z
level: info
service: user-api
method: POST
path: /api/users/create
status: 201
duration_ms: {}
user_id: user_{}
request_id: req_{}_{}"#,
            i, i % 60, 15 + (i * 3) % 100, i % 1000, i, i % 10000
        ))
        .collect::<Vec<_>>()
        .join("\n---\n");

    (logs_tt, logs_json, logs_yaml)
}

fn bench_token_count_tiny(c: &mut Criterion) {
    let (tt_content, json_content, yaml_content) = load_test_data();
    let bpe = cl100k_base().expect("Failed to load tokenizer");
    
    let mut group = c.benchmark_group("token_count_tiny");
    
    // Measure actual token counts first
    let tt_tokens = bpe.encode_with_special_tokens(&tt_content).len();
    let json_tokens = bpe.encode_with_special_tokens(&json_content).len();
    let yaml_tokens = bpe.encode_with_special_tokens(&yaml_content).len();
    
    println!("\n==== TOKEN ANALYSIS: TINY DATASET ====");
    println!("Triplettes: {} tokens", tt_tokens);
    println!("JSON:       {} tokens", json_tokens);
    println!("YAML:       {} tokens", yaml_tokens);
    println!("TT vs JSON: {:.1}% tokens ({:.1}% savings)", 
             (tt_tokens as f64 / json_tokens as f64) * 100.0,
             (1.0 - (tt_tokens as f64 / json_tokens as f64)) * 100.0);
    println!("TT vs YAML: {:.1}% tokens ({:.1}% savings)", 
             (tt_tokens as f64 / yaml_tokens as f64) * 100.0,
             (1.0 - (tt_tokens as f64 / yaml_tokens as f64)) * 100.0);
    
    group.throughput(Throughput::Elements(tt_tokens as u64));
    
    group.bench_function("triplettes", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&tt_content))
    });
    
    group.bench_function("json", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&json_content))
    });
    
    group.bench_function("yaml", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&yaml_content))
    });
    
    group.finish();
}

fn bench_token_count_config(c: &mut Criterion) {
    let (tt_content, json_content, yaml_content) = create_config_datasets();
    let bpe = cl100k_base().expect("Failed to load tokenizer");
    
    let mut group = c.benchmark_group("token_count_config");
    
    // Measure actual token counts
    let tt_tokens = bpe.encode_with_special_tokens(&tt_content).len();
    let json_tokens = bpe.encode_with_special_tokens(&json_content).len();
    let yaml_tokens = bpe.encode_with_special_tokens(&yaml_content).len();
    
    println!("\n==== TOKEN ANALYSIS: CONFIG DATASET ====");
    println!("Triplettes: {} tokens", tt_tokens);
    println!("JSON:       {} tokens", json_tokens);
    println!("YAML:       {} tokens", yaml_tokens);
    println!("TT vs JSON: {:.1}% tokens ({:.1}% savings)", 
        (tt_tokens as f64 / json_tokens as f64) * 100.0,
        (1.0 - (tt_tokens as f64 / json_tokens as f64)) * 100.0);
    println!("TT vs YAML: {:.1}% tokens ({:.1}% savings)", 
        (tt_tokens as f64 / yaml_tokens as f64) * 100.0,
        (1.0 - (tt_tokens as f64 / yaml_tokens as f64)) * 100.0);
    
    group.throughput(Throughput::Elements(tt_tokens as u64));
    
    group.bench_function("triplettes", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&tt_content))
    });
    
    group.bench_function("json", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&json_content))
    });
    
    group.bench_function("yaml", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&yaml_content))
    });
    
    group.finish();
}

fn bench_token_count_logs(c: &mut Criterion) {
    let (tt_content, json_content, yaml_content) = create_log_datasets();
    let bpe = cl100k_base().expect("Failed to load tokenizer");
    
    let mut group = c.benchmark_group("token_count_logs");
    
    // Measure actual token counts
    let tt_tokens = bpe.encode_with_special_tokens(&tt_content).len();
    let json_tokens = bpe.encode_with_special_tokens(&json_content).len();
    let yaml_tokens = bpe.encode_with_special_tokens(&yaml_content).len();
    
    println!("\n==== TOKEN ANALYSIS: LOGS DATASET ====");
    println!("Triplettes: {} tokens", tt_tokens);
    println!("JSON:       {} tokens", json_tokens);
    println!("YAML:       {} tokens", yaml_tokens);
    println!("TT vs JSON: {:.1}% tokens ({:.1}% savings)", 
        (tt_tokens as f64 / json_tokens as f64) * 100.0,
        (1.0 - (tt_tokens as f64 / json_tokens as f64)) * 100.0);
    println!("TT vs YAML: {:.1}% tokens ({:.1}% savings)", 
        (tt_tokens as f64 / yaml_tokens as f64) * 100.0,
        (1.0 - (tt_tokens as f64 / yaml_tokens as f64)) * 100.0);
    
    group.throughput(Throughput::Elements(tt_tokens as u64));
    
    group.bench_function("triplettes", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&tt_content))
    });
    
    group.bench_function("json", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&json_content))
    });
    
    group.bench_function("yaml", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&yaml_content))
    });
    
    group.finish();
}

fn bench_llm_cost_analysis(c: &mut Criterion) {
    let (config_tt, config_json, config_yaml) = create_config_datasets();
    let bpe = cl100k_base().expect("Failed to load tokenizer");
    
    // GPT-4o pricing (as of 2024): $0.0025 per 1K input tokens, $0.010 per 1K output tokens
    const GPT4O_INPUT_COST_PER_1K: f64 = 0.0025;
    const GPT4O_OUTPUT_COST_PER_1K: f64 = 0.010;
    
    // Simulate a typical prompt: "Convert this configuration to environment variables:"
    let prompt_prefix = "Convert this configuration to environment variables:\n\n";
    let prompt_suffix = "\n\nProvide the output as a shell script with export statements.";
    
    let tt_prompt = format!("{}{}{}", prompt_prefix, config_tt, prompt_suffix);
    let json_prompt = format!("{}{}{}", prompt_prefix, config_json, prompt_suffix);
    let yaml_prompt = format!("{}{}{}", prompt_prefix, config_yaml, prompt_suffix);
    
    let tt_tokens = bpe.encode_with_special_tokens(&tt_prompt).len();
    let json_tokens = bpe.encode_with_special_tokens(&json_prompt).len();
    let yaml_tokens = bpe.encode_with_special_tokens(&yaml_prompt).len();
    
    // Assume similar output token count (200 tokens for env vars)
    const OUTPUT_TOKENS: usize = 200;
    
    let tt_cost = (tt_tokens as f64 / 1000.0) * GPT4O_INPUT_COST_PER_1K + (OUTPUT_TOKENS as f64 / 1000.0) * GPT4O_OUTPUT_COST_PER_1K;
    let json_cost = (json_tokens as f64 / 1000.0) * GPT4O_INPUT_COST_PER_1K + (OUTPUT_TOKENS as f64 / 1000.0) * GPT4O_OUTPUT_COST_PER_1K;
    let yaml_cost = (yaml_tokens as f64 / 1000.0) * GPT4O_INPUT_COST_PER_1K + (OUTPUT_TOKENS as f64 / 1000.0) * GPT4O_OUTPUT_COST_PER_1K;
    
    println!("\n==== GPT-4o COST ANALYSIS ====");
    println!("Per request:");
    println!("  Triplettes: {} tokens, ${:.6}", tt_tokens, tt_cost);
    println!("  JSON:       {} tokens, ${:.6}", json_tokens, json_cost);
    println!("  YAML:       {} tokens, ${:.6}", yaml_tokens, yaml_cost);
    println!("  TT savings vs JSON: ${:.6} ({:.1}%)", json_cost - tt_cost, ((json_cost - tt_cost) / json_cost) * 100.0);
    println!("  TT savings vs YAML: ${:.6} ({:.1}%)", yaml_cost - tt_cost, ((yaml_cost - tt_cost) / yaml_cost) * 100.0);
    
    // At scale: 1000 requests per day
    println!("\nDaily cost (1000 requests):");
    println!("  Triplettes: ${:.2}", tt_cost * 1000.0);
    println!("  JSON:       ${:.2}", json_cost * 1000.0);
    println!("  YAML:       ${:.2}", yaml_cost * 1000.0);
    
    // At scale: 1M requests per month
    println!("\nMonthly cost (1M requests):");
    println!("  Triplettes: ${:.2}", tt_cost * 1000000.0);
    println!("  JSON:       ${:.2}", json_cost * 1000000.0);
    println!("  YAML:       ${:.2}", yaml_cost * 1000000.0);
    println!("  Monthly savings vs JSON: ${:.2}", (json_cost - tt_cost) * 1000000.0);
    
    let mut group = c.benchmark_group("llm_cost_simulation");
    group.throughput(Throughput::Elements(tt_tokens as u64));
    
    group.bench_function("triplettes_prompt", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&tt_prompt))
    });
    
    group.bench_function("json_prompt", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&json_prompt))
    });
    
    group.bench_function("yaml_prompt", |b| {
        b.iter(|| bpe.encode_with_special_tokens(&yaml_prompt))
    });
    
    group.finish();
}

fn bench_model_comparison(c: &mut Criterion) {
    let (config_tt, config_json, _) = create_config_datasets();
    
    // Test different tokenizers for different models
    let cl100k = cl100k_base().expect("Failed to load cl100k tokenizer"); // GPT-4, GPT-3.5-turbo
    
    let mut group = c.benchmark_group("model_tokenizer_comparison");
    
    // GPT-4/GPT-3.5 (cl100k_base)
    let tt_cl100k = cl100k.encode_with_special_tokens(&config_tt).len();
    let json_cl100k = cl100k.encode_with_special_tokens(&config_json).len();
    
    println!("\n==== MODEL TOKENIZER COMPARISON ====");
    println!("cl100k_base (GPT-4/3.5):");
    println!("  Triplettes: {} tokens", tt_cl100k);
    println!("  JSON:       {} tokens", json_cl100k);
    println!("  Ratio:      {:.3} (TT/JSON)", tt_cl100k as f64 / json_cl100k as f64);
    println!("  Savings:    {:.1}%", (1.0 - (tt_cl100k as f64 / json_cl100k as f64)) * 100.0);
    
    group.throughput(Throughput::Elements(tt_cl100k as u64));
    
    group.bench_function("cl100k_triplettes", |b| {
        b.iter(|| cl100k.encode_with_special_tokens(&config_tt))
    });
    
    group.bench_function("cl100k_json", |b| {
        b.iter(|| cl100k.encode_with_special_tokens(&config_json))
    });
    
    group.finish();
}

criterion_group!(
    token_benches,
    bench_token_count_tiny,
    bench_token_count_config,
    bench_token_count_logs,
    bench_llm_cost_analysis,
    bench_model_comparison
);
criterion_main!(token_benches);
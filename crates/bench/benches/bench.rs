use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};
use std::fs;
use tiktoken_rs::cl100k_base;

// -----------------------------------------------------------------------------
// Static helpers
// -----------------------------------------------------------------------------
const GPT4O_IN: f64 = 0.0025;   // $ per 1K input
const GPT4O_OUT: f64 = 0.010;   // $ per 1K output
const OUT_TOK: usize = 200;     // simulated response size

fn cost(tokens_in: usize) -> f64 {
    (tokens_in as f64 / 1_000.0) * GPT4O_IN + (OUT_TOK as f64 / 1_000.0) * GPT4O_OUT
}

fn pct(a: usize, b: usize) -> f64 { (a as f64 / b as f64) * 100.0 }

// -----------------------------------------------------------------------------
// Dataset loading
// -----------------------------------------------------------------------------
#[derive(Clone)]
struct Dataset {
    name: &'static str,
    tt:   String,
    json: String,
    yaml: String,
}

impl Dataset {
    fn from_files(name: &'static str, stem: &str) -> Self {
        let path = |ext| format!("bench_data/{stem}.{ext}");
        Self {
            name,
            tt:   fs::read_to_string(path("tt")).unwrap(),
            json: fs::read_to_string(path("json")).unwrap(),
            yaml: fs::read_to_string(path("yml")).unwrap(),
        }
    }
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

fn create_large_dataset(base_content: &str, multiplier: usize) -> String {
    (0..multiplier)
        .map(|i| base_content.replace("config", &format!("config{}", i)))
        .collect::<Vec<_>>()
        .join("\n")
}

lazy_static::lazy_static! {
    static ref DATASETS: Vec<Dataset> = vec![
        Dataset::from_files("tiny", "tiny"),
        {
            // synthetic "config" data – generated once at start-up
            let (tt, js, yml) = create_config_datasets();
            Dataset { name: "config", tt, json: js, yaml: yml }
        },
        {
            let (tt, js, yml) = create_log_datasets();
            Dataset { name: "logs", tt, json: js, yaml: yml }
        },
    ];
}

// -----------------------------------------------------------------------------
// 1) TOKEN COUNT + GPT-4o cost
// -----------------------------------------------------------------------------
fn bench_tokens(c: &mut Criterion) {
    let bpe = cl100k_base().expect("tokeniser");

    let mut g = c.benchmark_group("llm_tokens");
    for ds in DATASETS.iter() {
        // one encode per format – the benchmark itself is *NOT* about speed,
        // we just want the numbers and the black_box prevents folding.
        let counts = |txt: &str| bpe.encode_with_special_tokens(black_box(txt)).len();
        let tt   = counts(&ds.tt);
        let json = counts(&ds.json);
        let yaml = counts(&ds.yaml);

        println!("\n==== TOKEN ANALYSIS: {} ====", ds.name);
        println!("Triplettes: {tt}");
        println!("JSON:       {json}");
        println!("YAML:       {yaml}");
        println!("TT vs JSON: {:.1}%  ({:.1}% savings)", pct(tt, json), 100.0 - pct(tt, json));
        println!("TT vs YAML: {:.1}%  ({:.1}% savings)", pct(tt, yaml), 100.0 - pct(tt, yaml));

        // tiny bench so Criterion still shows a chart
        g.throughput(Throughput::Elements(tt as u64));
        g.bench_with_input(BenchmarkId::new("encode_tt", ds.name), &ds.tt,  |b,s| {
            b.iter(|| bpe.encode_with_special_tokens(black_box(s)))
        });
    }
    g.finish();
}

// -----------------------------------------------------------------------------
// 2) GPT-4o prompt-cost simulation on the "config" dataset
// -----------------------------------------------------------------------------
fn bench_cost(c: &mut Criterion) {
    let ds = DATASETS.iter().find(|d| d.name == "config").unwrap();
    let bpe = cl100k_base().unwrap();

    let prefix = "Convert this configuration to environment variables:\n\n";
    let suffix = "\n\nProvide as a shell script.";
    let p = |body: &str| format!("{prefix}{body}{suffix}");

    let tt   = p(&ds.tt);
    let json = p(&ds.json);
    let yaml = p(&ds.yaml);

    let t_tt   = bpe.encode_with_special_tokens(&tt  ).len();
    let t_json = bpe.encode_with_special_tokens(&json).len();
    let t_yaml = bpe.encode_with_special_tokens(&yaml).len();

    let c_tt   = cost(t_tt);
    let c_json = cost(t_json);
    let c_yaml = cost(t_yaml);

    println!("\n==== GPT-4o COST (config) ====");
    println!("Triplettes: {t_tt} tokens  –  ${c_tt:.4}");
    println!("JSON:       {t_json} tokens –  ${c_json:.4}");
    println!("YAML:       {t_yaml} tokens –  ${c_yaml:.4}");
    println!("TT saves vs JSON: ${:.4} ({:.1}%)", c_json - c_tt, 100.0*(c_json-c_tt)/c_json);

    let mut g = c.benchmark_group("llm_cost_encode");
    g.throughput(Throughput::Elements(t_tt as u64));
    g.bench_function("prompt_tt",   |b| b.iter(|| bpe.encode_with_special_tokens(black_box(&tt))));
    g.bench_function("prompt_json", |b| b.iter(|| bpe.encode_with_special_tokens(black_box(&json))));
    g.bench_function("prompt_yaml", |b| b.iter(|| bpe.encode_with_special_tokens(black_box(&yaml))));
    g.finish();
}

// -----------------------------------------------------------------------------
// 3) Parsing speed (tiny / medium / flat) – unchanged but DRY-ed a bit
// -----------------------------------------------------------------------------
fn bench_parsing(c: &mut Criterion) {
    use tt_core::parse_line;

    fn bench_ds(c: &mut Criterion, ds: &Dataset, group: &str, sample: usize) {
        let mut g = c.benchmark_group(group);
        g.sample_size(sample);
        g.throughput(Throughput::Bytes(ds.tt.len() as u64));

        // --- Triplettes
        g.bench_function("tt", |b| {
            b.iter_batched(
                || ds.tt.lines().collect::<Vec<_>>(),
                |lines| { for l in lines { if !l.trim().is_empty() && !l.starts_with('@') { let _ = parse_line(l); } } },
                BatchSize::LargeInput)
        });

        // --- JSON
        g.bench_function("json", |b| {
            b.iter(|| { let _: serde_json::Value = serde_json::from_str(black_box(&ds.json)).unwrap(); })
        });

        // --- YAML
        g.bench_function("yaml", |b| {
            b.iter(|| {
                for doc in ds.yaml.split("\n---\n") {
                    let _: serde_yaml::Value = serde_yaml::from_str(black_box(doc)).unwrap();
                }
            })
        });
        g.finish();
    }

    let tiny   = DATASETS.iter().find(|d| d.name == "tiny").unwrap();
    bench_ds(c, tiny,   "parse_tiny",   50);

    // build synthetic "medium" once
    let medium_tt   = create_large_dataset(&tiny.tt, 100);
    let medium_json = format!("[{}]", (0..100).map(|i| tiny.json.replace("config", &format!("config{i}"))).collect::<Vec<_>>().join(","));
    let medium_yaml = (0..100).map(|i| tiny.yaml.replace("config", &format!("config{i}"))).collect::<Vec<_>>().join("\n---\n");
    let medium = Dataset { name: "medium", tt: medium_tt, json: medium_json, yaml: medium_yaml };
    bench_ds(c, &medium, "parse_medium", 20);

    // flat logs as before
    let (tt, js, y) = create_log_datasets();
    let flat = Dataset { name: "flat", tt, json: js, yaml: y };
    bench_ds(c, &flat, "parse_flat_logs", 10);
}

// -----------------------------------------------------------------------------
// 4) Escape sequence processing benchmark
// -----------------------------------------------------------------------------
fn bench_escape_sequences(c: &mut Criterion) {
    use tt_core::parse_line;
    
    let test_cases = vec![
        ("no_escapes", "simple | field | value"),
        ("with_pipes", r"complex | field\|with\|pipes | value"),
        ("with_newlines", r"multiline | field\nwith\nnewlines | value"),
        ("mixed_escapes", r"complex | field\\with\|mixed\nescapes | value"),
        ("heavy_escapes", r"heavy | \|\|\|\n\n\n\\\\\\\\ | value"),
    ];
    
    let mut group = c.benchmark_group("escape_processing");
    
    for (name, input) in test_cases {
        group.throughput(Throughput::Bytes(input.len() as u64));
        group.bench_function(name, |b| {
            b.iter(|| parse_line(black_box(input)))
        });
    }
    
    group.finish();
}

// -----------------------------------------------------------------------------
// 5) Serialization benchmark
// -----------------------------------------------------------------------------
fn bench_serialization(c: &mut Criterion) {
    // Create test triples for serialization
    let test_triples: Vec<tt_core::Triple> = (0..100)
        .map(|i| tt_core::triple!(
            format!("subject{}", i),
            format!("predicate{}", i), 
            format!("object{}", i)
        ))
        .collect();
    
    // Equivalent JSON objects
    let json_objects: Vec<serde_json::Value> = (0..100)
        .map(|i| serde_json::json!({
            "subject": format!("subject{}", i),
            "predicate": format!("predicate{}", i),
            "object": format!("object{}", i)
        }))
        .collect();
    
    let mut group = c.benchmark_group("serialization");
    group.throughput(Throughput::Elements(test_triples.len() as u64));
    
    group.bench_function("triplettes", |b| {
        b.iter(|| {
            for triple in &test_triples {
                let _ = tt_core::to_string(black_box(triple));
            }
        })
    });
    
    group.bench_function("serde_json", |b| {
        b.iter(|| {
            for obj in &json_objects {
                let _ = serde_json::to_string(black_box(obj)).unwrap();
            }
        })
    });
    
    group.finish();
}

// -----------------------------------------------------------------------------
// Criterion hooks
// -----------------------------------------------------------------------------
criterion_group!(
    benches, 
    bench_parsing, 
    bench_tokens, 
    bench_cost,
    bench_escape_sequences,
    bench_serialization
);
criterion_main!(benches);
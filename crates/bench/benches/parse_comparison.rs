use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use std::fs;

fn load_test_data() -> (String, String, String) {
    let tt_content = fs::read_to_string("bench_data/tiny.tt")
        .expect("Failed to load tiny.tt");
    let json_content = fs::read_to_string("bench_data/tiny.json")
        .expect("Failed to load tiny.json");
    let yaml_content = fs::read_to_string("bench_data/tiny.yml")
        .expect("Failed to load tiny.yml");
    
    (tt_content, json_content, yaml_content)
}

fn create_large_dataset(base_content: &str, multiplier: usize) -> String {
    (0..multiplier)
        .map(|i| base_content.replace("config", &format!("config{}", i)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn bench_parse_tiny(c: &mut Criterion) {
    let (tt_content, json_content, yaml_content) = load_test_data();
    
    let mut group = c.benchmark_group("parse_tiny");
    group.throughput(Throughput::Bytes(tt_content.len() as u64));
    
    group.bench_function("triplettes", |b| {
        b.iter_batched(
            || tt_content.lines().collect::<Vec<_>>(),
            |lines| {
                for line in lines {
                    let line = line.trim();
                    if !line.is_empty() && !line.starts_with('@') {
                        let _ = tt_core::parse_line(line);
                    }
                }
            },
            BatchSize::SmallInput
        )
    });
    
    group.bench_function("serde_json", |b| {
        b.iter(|| {
            let _: serde_json::Value = serde_json::from_str(&json_content).unwrap();
        })
    });
    
    group.bench_function("serde_yaml", |b| {
        b.iter(|| {
            let _: serde_yaml::Value = serde_yaml::from_str(&yaml_content).unwrap();
        })
    });
    
    group.finish();
}

fn bench_parse_medium(c: &mut Criterion) {
    let (tt_base, json_base, yaml_base) = load_test_data();
    
    // Create medium-sized datasets (100x the base)
    let tt_content = create_large_dataset(&tt_base, 100);
    let json_content = format!("[{}]", (0..100)
        .map(|i| json_base.replace("config", &format!("config{}", i)))
        .collect::<Vec<_>>()
        .join(","));
    let yaml_content = (0..100)
        .map(|i| yaml_base.replace("config", &format!("config{}", i)))
        .collect::<Vec<_>>()
        .join("\n---\n");
    
    let mut group = c.benchmark_group("parse_medium");
    group.throughput(Throughput::Bytes(tt_content.len() as u64));
    group.sample_size(20); // Fewer samples for larger datasets
    
    group.bench_function("triplettes", |b| {
        b.iter_batched(
            || tt_content.lines().collect::<Vec<_>>(),
            |lines| {
                for line in lines {
                    let line = line.trim();
                    if !line.is_empty() && !line.starts_with('@') {
                        let _ = tt_core::parse_line(line);
                    }
                }
            },
            BatchSize::LargeInput
        )
    });
    
    group.bench_function("serde_json", |b| {
        b.iter(|| {
            let _: serde_json::Value = serde_json::from_str(&json_content).unwrap();
        })
    });
    
    group.bench_function("serde_yaml", |b| {
        b.iter(|| {
            // Parse each YAML document separately (they're separated by ---)
            let docs: Vec<serde_yaml::Value> = yaml_content
                .split("\n---\n")
                .map(|doc| serde_yaml::from_str(doc).unwrap())
                .collect();
            docs
        })
    });
    
    group.finish();
}

fn bench_parse_flat_data(c: &mut Criterion) {
    // Simulate flat log-like data
    let flat_tt = (0..1000)
        .map(|i| format!("log{} | level | info\nlog{} | message | Processing request {}\nlog{} | timestamp | 2024-01-01T12:00:{:02}Z", i, i, i, i, i % 60))
        .collect::<Vec<_>>()
        .join("\n");
    
    let flat_json = format!("[{}]", (0..1000)
        .map(|i| format!(r#"{{"id":"log{}","level":"info","message":"Processing request {}","timestamp":"2024-01-01T12:00:{:02}Z"}}"#, i, i, i % 60))
        .collect::<Vec<_>>()
        .join(","));
    
    let flat_yaml = (0..1000)
        .map(|i| format!("id: log{}\nlevel: info\nmessage: Processing request {}\ntimestamp: 2024-01-01T12:00:{:02}Z", i, i, i % 60))
        .collect::<Vec<_>>()
        .join("\n---\n");
    
    let mut group = c.benchmark_group("parse_flat_logs");
    group.throughput(Throughput::Bytes(flat_tt.len() as u64));
    group.sample_size(10);
    
    group.bench_function("triplettes", |b| {
        b.iter_batched(
            || flat_tt.lines().collect::<Vec<_>>(),
            |lines| {
                for line in lines {
                    let line = line.trim();
                    if !line.is_empty() {
                        let _ = tt_core::parse_line(line);
                    }
                }
            },
            BatchSize::LargeInput
        )
    });
    
    group.bench_function("serde_json", |b| {
        b.iter(|| {
            let _: serde_json::Value = serde_json::from_str(&flat_json).unwrap();
        })
    });
    
    group.bench_function("serde_yaml", |b| {
        b.iter(|| {
            // Parse each YAML document separately (they're separated by ---)
            let docs: Vec<serde_yaml::Value> = flat_yaml
                .split("\n---\n")
                .map(|doc| serde_yaml::from_str(doc).unwrap())
                .collect();
            docs
        })
    });
    
    group.finish();
}

fn bench_escape_sequences(c: &mut Criterion) {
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
            b.iter(|| tt_core::parse_line(input))
        });
    }
    
    group.finish();
}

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
                let _ = tt_core::to_string(triple);
            }
        })
    });
    
    group.bench_function("serde_json", |b| {
        b.iter(|| {
            for obj in &json_objects {
                let _ = serde_json::to_string(obj).unwrap();
            }
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_parse_tiny,
    bench_parse_medium,
    bench_parse_flat_data,
    bench_escape_sequences,
    bench_serialization
);
criterion_main!(benches);
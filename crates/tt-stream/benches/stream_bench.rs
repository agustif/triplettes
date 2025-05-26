use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use std::fs;
use std::io::{BufRead, BufReader, Cursor};
use tt_core::parse_line;
use tt_stream::{RawTripleStream, TripleStream};

fn create_test_data(size: usize) -> String {
    let base = "user | name | Alice\nuser | email | alice@example.com\nuser | age | 30\n";
    let mut data = String::with_capacity(base.len() * size);
    
    for i in 0..size {
        data.push_str(&base.replace("Alice", &format!("User{}", i)));
    }
    
    data
}

fn bench_tiny_stream(c: &mut Criterion) {
    let data = create_test_data(10); // 30 lines
    let data_bytes = data.as_bytes();
    let triple_count = data.lines().filter(|l| !l.trim().is_empty()).count() as u64;
    
    let mut group = c.benchmark_group("stream_tiny");
    group.throughput(Throughput::Elements(triple_count));
    
    // Benchmark line-by-line parsing (current approach) - using BufReader for fair comparison
    group.bench_function("line_by_line", |b| {
        b.iter_batched(
            || {
                let cursor = Cursor::new(data_bytes);
                BufReader::new(cursor)
            },
            |mut reader| {
                let mut count = 0;
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break, // EOF
                        Ok(_) => {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                if let Ok(_) = parse_line(trimmed) {
                                    count += 1;
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                count
            },
            BatchSize::SmallInput
        )
    });
    
    // Benchmark TripleStream
    group.bench_function("triple_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = TripleStream::new(cursor);
                stream.count()
            },
            BatchSize::SmallInput
        )
    });
    
    // Benchmark RawTripleStream
    group.bench_function("raw_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = RawTripleStream::new(cursor);
                stream.count()
            },
            BatchSize::SmallInput
        )
    });
    
    group.finish();
}

fn bench_medium_stream(c: &mut Criterion) {
    let data = create_test_data(100); // 300 lines
    let data_bytes = data.as_bytes();
    let triple_count = data.lines().filter(|l| !l.trim().is_empty()).count() as u64;
    
    let mut group = c.benchmark_group("stream_medium");
    group.throughput(Throughput::Elements(triple_count));
    group.sample_size(20);
    
    // Benchmark line-by-line parsing (current approach) - using BufReader for fair comparison
    group.bench_function("line_by_line", |b| {
        b.iter_batched(
            || {
                let cursor = Cursor::new(data_bytes);
                BufReader::new(cursor)
            },
            |mut reader| {
                let mut count = 0;
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break, // EOF
                        Ok(_) => {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                if let Ok(_) = parse_line(trimmed) {
                                    count += 1;
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                count
            },
            BatchSize::LargeInput
        )
    });
    
    // Benchmark TripleStream
    group.bench_function("triple_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = TripleStream::new(cursor);
                stream.count()
            },
            BatchSize::PerIteration
        )
    });
    
    // Benchmark RawTripleStream
    group.bench_function("raw_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = RawTripleStream::new(cursor);
                stream.count()
            },
            BatchSize::PerIteration
        )
    });
    
    group.finish();
}

fn bench_large_stream(c: &mut Criterion) {
    let data = create_test_data(1000); // 3000 lines
    let data_bytes = data.as_bytes();
    let triple_count = data.lines().filter(|l| !l.trim().is_empty()).count() as u64;
    
    let mut group = c.benchmark_group("stream_large");
    group.throughput(Throughput::Elements(triple_count));
    group.sample_size(10);
    
    // Benchmark line-by-line parsing (current approach) - using BufReader for fair comparison
    group.bench_function("line_by_line", |b| {
        b.iter_batched(
            || {
                let cursor = Cursor::new(data_bytes);
                BufReader::new(cursor)
            },
            |mut reader| {
                let mut count = 0;
                let mut line = String::with_capacity(256); // Pre-allocate for better performance
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break, // EOF
                        Ok(_) => {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                if let Ok(_) = parse_line(trimmed) {
                                    count += 1;
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
                count
            },
            BatchSize::PerIteration
        )
    });
    
    // Benchmark TripleStream
    group.bench_function("triple_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = TripleStream::new(cursor);
                stream.count()
            },
            BatchSize::PerIteration
        )
    });
    
    // Benchmark RawTripleStream
    group.bench_function("raw_stream", |b| {
        b.iter_batched(
            || Cursor::new(data_bytes),
            |cursor| {
                let stream = RawTripleStream::new(cursor);
                stream.count()
            },
            BatchSize::LargeInput
        )
    });
    
    group.finish();
}

fn bench_buffer_size_impact(c: &mut Criterion) {
    let data = create_test_data(500);
    let data_bytes = data.as_bytes();
    let triple_count = data.lines().filter(|l| !l.trim().is_empty()).count() as u64;
    
    let mut group = c.benchmark_group("buffer_sizes");
    group.throughput(Throughput::Elements(triple_count));
    group.sample_size(10);
    
    // Test different buffer sizes for BufReader
    for &size in &[512, 4096, 16384, 65536] {
        group.bench_with_input(format!("buf_{}", size), &size, |b, &size| {
            b.iter_batched(
                || {
                    let cursor = Cursor::new(data_bytes);
                    BufReader::with_capacity(size, cursor)
                },
                |reader| {
                    let stream = TripleStream::new(reader);
                    stream.count()
                },
                BatchSize::LargeInput
            )
        });
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_tiny_stream,
    bench_medium_stream,
    bench_large_stream,
    bench_buffer_size_impact
);
criterion_main!(benches);
use std::sync::Arc;
use std::thread;

use bounded_mpmc_queue::{BoundedQueue, MpmcQueue};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark_throughput(c: &mut Criterion) {
    let mut group = c.benchmark_group("mpmc_queue");

    let thread_counts = [1, 2, 4, 8];
    let capacities = [64, 256, 1024];

    for &threads in &thread_counts {
        for &capacity in &capacities {
            group.bench_function(format!("{} threads, capacity {}", threads, capacity), |b| {
                b.iter(|| {
                    let queue = Arc::new(MpmcQueue::new(capacity));

                    let producers: Vec<_> = (0..threads)
                        .map(|_| {
                            let queue = queue.clone();
                            thread::spawn(move || {
                                for i in 0..1000 {
                                    queue.push(i);
                                }
                            })
                        })
                        .collect();

                    let consumers: Vec<_> = (0..threads)
                        .map(|_| {
                            let queue = queue.clone();
                            thread::spawn(move || {
                                for _ in 0..1000 {
                                    queue.pop();
                                }
                            })
                        })
                        .collect();

                    for p in producers {
                        p.join().unwrap();
                    }

                    for c in consumers {
                        c.join().unwrap();
                    }
                });
            });
        }
    }

    group.finish();
}

criterion_group!(benches, benchmark_throughput);
criterion_main!(benches);

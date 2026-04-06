# Bounded MPMC Queue in Rust

## Overview

This project implements a bound multi-producer multi-consumer queue using only standard Rust Library.

## Design

- Backing Structure: VecDeque
- Synchronization:
  - Mutex for mutual exclusion
  - Condvar for blocking procedures/consumers

## Features

- Blocking push/pop
- Non-Blocking try_push/try_pop
- Fully thread-safe

## Benchmarks

Measured throughput across:

- Thread counts: 1, 2, 4, 8
- Capacities: 64, 256, 1024
- Symmetric + asymmetric workloads

### Run benchmarks:

```bash
cargo bench
```

### Results

```md
- Summary: results/summary.md
- Raw output: results/benchmarks.txt
```

Benchmarks were executed in release mode (default for cargo bench).

### Observations (high-level)

- Throughput decreases as contention increases
- Larger queue capacities reduce blocking frequency
- Performance scales well up to moderate thread counts, after which lock contention dominates

## Tests

```bash
cargo test
```

## Tradeoffs

- Simpler than lock-free design
- Prioritizes correctness over maximum throughput

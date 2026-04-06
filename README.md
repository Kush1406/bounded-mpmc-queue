# Bounded MPMC Queue in Rust

## Overview

This project implements a bound multi-producer multi-consumer queue using only standard Rust Library.

## Design

- Backing Structure: VecQueue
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
- Capacitities: 64, 256, 1024
- Symmetric + assymetric workloads

Run:

```
cargo bench
```

## Tests

```
cargo test
```

## Tradeoffs

- Simpler than lock-free design
- Prioritizes correctness over maximum throughput

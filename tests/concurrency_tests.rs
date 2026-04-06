use std::sync::Arc;
use std::thread;

use bounded_mpmc_queue::{BoundedQueue, MpmcQueue};

#[test]
fn single_thread_push_pop() {
    let queue = MpmcQueue::new(10);
    queue.push(1);
    queue.push(2);
    assert_eq!(queue.pop(), 1);
    assert_eq!(queue.pop(), 2);
}

#[test]
fn multi_producer_multi_consumer() {
    let queue = Arc::new(MpmcQueue::new(100));

    let producers: Vec<_> = (0..4)
        .map(|i| {
            let queue = queue.clone();
            thread::spawn(move || {
                for j in 0..1000 {
                    queue.push(i * 1000 + j);
                }
            })
        })
        .collect();

    let consumers: Vec<_> = (0..4)
        .map(|_| {
            let queue = queue.clone();
            thread::spawn(move || {
                let mut count = 0;
                while count < 1000 {
                    let _ = queue.pop();
                    count += 1;
                }
            })
        })
        .collect();

    // Wait for all threads to finish
    for p in producers {
        p.join().unwrap();
    }
    for c in consumers {
        c.join().unwrap();
    }
}

#[test]
fn try_push_full() {
    let queue = MpmcQueue::new(1);

    assert!(queue.try_push(1).is_ok());
    assert!(queue.try_push(2).is_err());
}

#[test]
fn try_pop_empty() {
    let queue = MpmcQueue::<i32>::new(1);
    assert_eq!(queue.try_pop(), None);
}

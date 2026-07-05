//! CHAPTER 10 — FEARLESS CONCURRENCY
//! Run me: `cargo run --example 10_concurrency`
//!
//! Rust's ownership rules make data races a COMPILE-TIME error.
//! Tools: threads, channels (message passing), Mutex + Arc (shared state).

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // ---- Spawning threads ---------------------------------------------------
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  [worker] tick {i}");
            thread::sleep(Duration::from_millis(10));
        }
        "worker finished" // threads can return values
    });
    println!("[main] doing other work...");
    let result = handle.join().unwrap(); // wait for it
    println!("[main] got: {result}");

    // `move` closures hand ownership to the thread — no dangling references:
    let data = vec![1, 2, 3];
    thread::spawn(move || println!("  [worker] owns {data:?}"))
        .join()
        .unwrap();

    // ---- Channels: "share memory by communicating" -----------------------------
    let (tx, rx) = mpsc::channel(); // multi-producer, single-consumer
    for id in 0..3 {
        let tx = tx.clone(); // clone the sender for each producer
        thread::spawn(move || {
            tx.send(format!("hello from thread {id}")).unwrap();
        });
    }
    drop(tx); // drop the original so the channel closes when workers finish
    for msg in rx { // rx is an iterator — ends when all senders are gone
        println!("received: {msg}");
    }

    // ---- Arc<Mutex<T>>: shared mutable state, safely ------------------------------
    // Arc = atomic Rc (thread-safe ref counting). Mutex = one accessor at a time.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = counter.lock().unwrap(); // blocks until acquired
            *n += 1;
        })); // lock releases automatically when `n` goes out of scope (RAII)
    }
    for h in handles { h.join().unwrap(); }
    println!("final count = {} (always exactly 10 — no data race possible)",
        *counter.lock().unwrap());

    // ---- Scoped threads: borrow local data without Arc (Rust 1.63+) -------------
    let numbers = vec![10, 20, 30, 40];
    let mut left_sum = 0;
    let mut right_sum = 0;
    thread::scope(|s| {
        let (left, right) = numbers.split_at(2);
        s.spawn(|| left_sum = left.iter().sum());
        s.spawn(|| right_sum = right.iter().sum());
    }); // scope guarantees both threads finish here
    println!("parallel sum = {}", left_sum + right_sum);
}

//! Lecture 13: threads, Send and Sync, Mutex, RwLock, channels, atomics.
//! Run with: cargo run --example l13_concurrency

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::thread;
use std::time::Duration;

fn main() {
    // 1. spawn + join. `move` gives the thread ownership of what it captures.
    let data: Vec<u64> = (1..=4).collect();
    let handle = thread::spawn(move || data.iter().sum::<u64>());
    println!(
        "sum from thread = {}",
        handle.join().expect("thread panicked")
    );

    // 2. Scoped threads may borrow from the stack, because the scope joins them all.
    let numbers: Vec<u64> = (1..=1_000).collect();
    let (left, right) = numbers.split_at(500);
    let total = thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u64>());
        let b = s.spawn(|| right.iter().sum::<u64>());
        a.join().unwrap() + b.join().unwrap()
    });
    println!("scoped total = {total}");

    // 3. Arc<Mutex<T>>: shared ownership across threads plus exclusive access.
    //    The data lives INSIDE the mutex, so you cannot touch it without locking.
    let counter = Arc::new(Mutex::new(0u64));
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..1_000 {
                    *counter.lock().unwrap() += 1;
                } // the guard unlocks when it goes out of scope at the end of each statement
            })
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
    println!("mutex counter = {}", counter.lock().unwrap());

    // 4. Atomics for simple counters: no lock at all.
    let hits = Arc::new(AtomicU64::new(0));
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1_000 {
                    hits.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("atomic counter = {}", hits.load(Ordering::Relaxed));

    // 5. RwLock: many readers or one writer.
    let cache: Arc<RwLock<HashMap<&str, u32>>> = Arc::new(RwLock::new(HashMap::new()));
    cache.write().unwrap().insert("head", 7);
    let readers: Vec<_> = (0..3)
        .map(|i| {
            let cache = Arc::clone(&cache);
            thread::spawn(move || (i, cache.read().unwrap().get("head").copied()))
        })
        .collect();
    for r in readers {
        let (i, value) = r.join().unwrap();
        println!("reader {i} saw {value:?}");
    }

    // 6. Channels: share memory by communicating. mpsc = many producers, one consumer.
    let (tx, rx) = mpsc::channel::<(usize, u64)>();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for n in 1..=3u64 {
                thread::sleep(Duration::from_millis(5 * (id as u64 + 1)));
                tx.send((id, n * n)).expect("receiver alive");
            }
        });
    }
    drop(tx); // drop the original sender so `rx` ends when all workers finish
    let mut received: Vec<(usize, u64)> = rx.iter().collect();
    received.sort();
    println!(
        "received {} messages, last = {:?}",
        received.len(),
        received.last()
    );

    // 7. Send and Sync are checked by the compiler. This does not compile:
    //
    //   let rc = std::rc::Rc::new(5);
    //   thread::spawn(move || println!("{rc}"));
    //   // error[E0277]: `Rc<i32>` cannot be sent between threads safely
    //
    // Rc's counter is not atomic, so Rc is not Send. Arc is the thread-safe version.
}

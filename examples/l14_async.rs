//! Lecture 14: async/await with tokio.
//! Run with: cargo run --example l14_async

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Semaphore, mpsc};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, timeout};

/// An `async fn` returns a Future. Nothing runs until the future is awaited.
async fn fetch(id: u32, delay_ms: u64) -> Result<String, String> {
    sleep(Duration::from_millis(delay_ms)).await; // yields to the runtime; does not block a thread
    if id == 13 {
        Err(format!("request {id} failed"))
    } else {
        Ok(format!("response {id}"))
    }
}

/// CPU-heavy or blocking work must not run on the async worker threads.
fn expensive_hash(input: u64) -> u64 {
    (0..2_000_000u64).fold(input, |acc, i| acc.rotate_left(5) ^ i)
}

/// `#[tokio::main]` builds a runtime and blocks on this async main.
#[tokio::main]
async fn main() {
    // 1. Sequential awaits take the sum of the delays.
    let start = Instant::now();
    let a = fetch(1, 50).await;
    let b = fetch(2, 50).await;
    println!(
        "sequential: {a:?} {b:?} in ~{}ms",
        start.elapsed().as_millis() / 10 * 10
    );

    // 2. join! polls both futures concurrently on one task.
    let start = Instant::now();
    let (a, b) = tokio::join!(fetch(1, 50), fetch(2, 50));
    println!(
        "joined:     {a:?} {b:?} in ~{}ms",
        start.elapsed().as_millis() / 10 * 10
    );

    // 3. spawn creates independent tasks. JoinSet collects them as they finish.
    let mut set = JoinSet::new();
    for id in [11, 12, 13] {
        set.spawn(fetch(id, 20));
    }
    let mut ok = 0;
    let mut failed = 0;
    while let Some(joined) = set.join_next().await {
        match joined.expect("task panicked") {
            Ok(_) => ok += 1,
            Err(_) => failed += 1,
        }
    }
    println!("spawned: {ok} ok, {failed} failed");

    // 4. timeout wraps any future with a deadline.
    let slow = timeout(Duration::from_millis(20), fetch(3, 200)).await;
    println!("timeout hit: {}", slow.is_err());

    // 5. select! races futures and cancels the losers by dropping them.
    let winner = tokio::select! {
        r = fetch(4, 80) => r,
        r = fetch(5, 10) => r,
    };
    println!("select winner: {winner:?}");

    // 6. Async channel: producer and consumer as separate tasks.
    let (tx, mut rx) = mpsc::channel::<u32>(4); // bounded: `send` waits when full (backpressure)
    let producer = tokio::spawn(async move {
        for n in 1..=5 {
            tx.send(n).await.expect("receiver alive");
        }
    });
    let mut sum = 0;
    while let Some(n) = rx.recv().await {
        sum += n;
    }
    producer.await.unwrap();
    println!("channel sum = {sum}");

    // 7. Shared state across tasks, with a semaphore limiting concurrency to 2.
    let results = Arc::new(Mutex::new(Vec::new()));
    let limit = Arc::new(Semaphore::new(2));
    let mut set = JoinSet::new();
    for id in 0..6u32 {
        let results = Arc::clone(&results);
        let limit = Arc::clone(&limit);
        set.spawn(async move {
            let _permit = limit.acquire().await.expect("semaphore open");
            let body = fetch(id, 10).await.unwrap_or_default();
            results.lock().await.push(body);
        });
    }
    while set.join_next().await.is_some() {}
    println!("collected {} responses", results.lock().await.len());

    // 8. spawn_blocking moves blocking work to a dedicated thread pool.
    let digest = tokio::task::spawn_blocking(|| expensive_hash(42))
        .await
        .unwrap();
    println!("blocking result is non-zero: {}", digest != 0);
}

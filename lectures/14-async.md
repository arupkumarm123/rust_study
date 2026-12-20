# Lecture 14: Async Rust with tokio

**Goal:** understand what a future is and use tokio for concurrent I/O.

**Example:** `cargo run --example l14_async` ([source](../examples/l14_async.rs))

## The model

```rust
async fn fetch(id: u32, delay_ms: u64) -> Result<String, String> {
    sleep(Duration::from_millis(delay_ms)).await;
    Ok(format!("response {id}"))
}
```

- Calling an `async fn` runs nothing. It returns a `Future`, a state machine the compiler generates.
- `.await` drives a future. At each `.await` the task may pause and give its thread to another task.
- The language defines futures but ships no runtime. You pick one. `tokio` is the standard choice for servers.

| | Java | Rust |
| --- | --- | --- |
| Unit of concurrency | Virtual thread | Task (a future given to the runtime) |
| Start of work | Eager | Lazy: nothing until awaited or spawned |
| Runtime | In the JVM | A library |
| Blocking call inside | Fine on a virtual thread | Stalls the worker thread |

## Concurrency primitives

```rust
let a = fetch(1, 50).await;                                // sequential
let (a, b) = tokio::join!(fetch(1, 50), fetch(2, 50));     // concurrent, same task

let mut set = JoinSet::new();                              // independent tasks
set.spawn(fetch(11, 20));
while let Some(joined) = set.join_next().await { /* ... */ }

let r = timeout(Duration::from_millis(20), fetch(3, 200)).await;   // deadline

let winner = tokio::select! {                              // race; losers are dropped
    r = fetch(4, 80) => r,
    r = fetch(5, 10) => r,
};
```

| Tool | Effect |
| --- | --- |
| `.await` | Run one future to completion |
| `join!`, `try_join!` | Run several concurrently, wait for all |
| `tokio::spawn`, `JoinSet` | Run as a separate task, possibly on another thread |
| `select!` | Wait for the first, cancel the rest |
| `timeout` | Cancel after a deadline |

## Cancellation is drop

A future that is dropped simply stops at its last `.await`. `select!` and `timeout` rely on this. The consequence: code after an `.await` may never run, so state that must be consistent should not span an `.await` half-updated.

## Shared state and channels

- `tokio::sync::Mutex`: use when the guard is held across an `.await`. Otherwise `std::sync::Mutex` is faster and fine.
- `tokio::sync::mpsc::channel(n)`: bounded. `send().await` waits when full, which gives backpressure.
- `Semaphore`: caps concurrency, for example at most two requests in flight.
- `oneshot`, `broadcast`, `watch`: single reply, fan-out, latest value.

## Do not block the runtime

A worker thread that runs CPU-heavy or blocking code cannot run other tasks.

```rust
let digest = tokio::task::spawn_blocking(|| expensive_hash(42)).await.unwrap();
```

Use `spawn_blocking` for synchronous file or database calls and heavy computation. This is exactly how a sync library, such as a ledger core, is called from an async HTTP handler.

## `Send` and `'static` on spawned tasks

`tokio::spawn` requires the future to be `Send + 'static`, because the task may move between threads and outlive the caller. Typical fixes:

- Clone an `Arc` and `move` it into the task.
- Do not hold an `Rc`, `RefCell` borrow or `std::sync::MutexGuard` across an `.await`.

## Async is harder than sync Rust

Error messages are longer, lifetimes interact with `.await`, and cancellation adds cases. Learn sync Rust well first. Use async where you have many concurrent I/O operations; for CPU-bound work, threads are simpler.

## Exercises

1. Fetch ten "URLs" (use `fetch` with different delays) with at most three in flight, and print results in completion order.
2. Write `async fn retry<F, Fut>(f: F, attempts: u32)` that retries a failing operation with a growing delay.
3. Build a pipeline of two tasks connected by a bounded channel of size 1. Add prints to see backpressure.
4. Replace `tokio::sync::Mutex` in the example with `std::sync::Mutex`. Does it compile? Why is it safe here?

## Check yourself

- What happens when you call an `async fn` and do not await the result?
- Why must a spawned future be `'static`?
- What does "cancellation is drop" imply for cleanup code?

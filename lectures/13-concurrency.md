# Lecture 13: Threads and shared state

**Goal:** write multi-threaded code where data races are compile errors.

**Example:** `cargo run --example l13_concurrency` ([source](../examples/l13_concurrency.rs))

## Threads

```rust
let data = vec![1u64, 2, 3, 4];
let handle = thread::spawn(move || data.iter().sum::<u64>());
let sum = handle.join().expect("thread panicked");
```

`thread::spawn` starts an OS thread. The closure needs `move` because the thread may outlive the caller, so it must own what it uses. `join` returns `Err` if the thread panicked.

## Scoped threads

```rust
let total = thread::scope(|s| {
    let a = s.spawn(|| left.iter().sum::<u64>());
    let b = s.spawn(|| right.iter().sum::<u64>());
    a.join().unwrap() + b.join().unwrap()
});
```

All threads are joined before `scope` returns, so they may borrow local data. No `Arc`, no `move`.

## Send and Sync

Two marker traits carry the whole safety story:

| Trait | Meaning | Not implemented by |
| --- | --- | --- |
| `Send` | A value may be moved to another thread | `Rc<T>`, raw pointers |
| `Sync` | `&T` may be shared between threads | `Cell<T>`, `RefCell<T>`, `Rc<T>` |

The compiler derives them automatically: a struct is `Send` if all its fields are. `thread::spawn` requires `Send`. Try to send an `Rc` to a thread and you get `E0277` at compile time. Java would compile the equivalent code and fail unpredictably at run time.

## Mutex: the data lives inside the lock

```rust
let counter = Arc::new(Mutex::new(0u64));
let c = Arc::clone(&counter);
thread::spawn(move || {
    *c.lock().unwrap() += 1;
});     // the guard unlocks when dropped
```

In Java a lock and the data it protects are separate, and nothing stops you reading the data without the lock. In Rust `Mutex<T>` owns the `T`. The only way to reach it is `lock()`, which returns a guard. Forgetting to lock is not possible, and neither is forgetting to unlock.

`lock()` returns a `Result` because of poisoning: if a thread panics while holding the lock, later callers are told.

| Type | Access |
| --- | --- |
| `Mutex<T>` | One thread at a time |
| `RwLock<T>` | Many readers or one writer |
| `AtomicU64`, `AtomicBool` | Lock-free single values |
| `OnceLock<T>` | Initialise once, read many times |

## Channels

```rust
let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send((id, id * id)).unwrap());
}
drop(tx);                           // otherwise rx never sees "closed"
for msg in rx { /* ... */ }
```

`send` moves the value into the channel, so the sender cannot touch it afterwards. `mpsc` is multi-producer, single-consumer.

## What Rust does not prevent

- **Deadlocks.** Lock in a consistent order and keep critical sections short.
- **Race conditions in logic.** Check-then-act across two lock acquisitions is still a bug.
- **Holding a guard too long.** Bind the guard in a small block, or `drop(guard)` before slow work.

## Choosing an approach

| Situation | Use |
| --- | --- |
| Parallel work on borrowed data | `thread::scope`, or the `rayon` crate |
| Shared mutable state | `Arc<Mutex<T>>` or `Arc<RwLock<T>>` |
| Pipeline of stages | Channels |
| Many I/O-bound tasks | Async (lecture 14) |

## Exercises

1. Sum a `Vec<u64>` of one million numbers using four scoped threads and `chunks`.
2. Build a word-frequency counter: four threads each process a slice of lines and merge into an `Arc<Mutex<HashMap<String, usize>>>`. Then rewrite it so each thread returns its own map and the main thread merges. Which holds the lock less?
3. Uncomment the `Rc` snippet in the example and read the error.
4. Write a worker pool: one channel of jobs shared through `Arc<Mutex<Receiver<Job>>>`, three workers, one result channel.

## Check yourself

- Why is `Rc` not `Send`?
- How does putting the data inside the `Mutex` remove a class of bugs?

# Lecture 10: Closures and iterators

**Goal:** write functional pipelines that compile to the same code as hand-written loops.

**Example:** `cargo run --example l10_closures_iterators` ([source](../examples/l10_closures_iterators.rs))

## Closures

```rust
let offset = 10;
let add = |x| x + offset;        // captures `offset` from the environment
```

A closure is an anonymous function that can capture variables. Each closure has its own unnamed type, so you accept one through a trait:

| Trait | Captures by | Can be called | Java analogy |
| --- | --- | --- | --- |
| `Fn` | Shared reference | Many times, concurrently | A pure lambda |
| `FnMut` | Mutable reference | Many times, one at a time | A lambda with mutable state |
| `FnOnce` | Value | Once | A lambda that consumes a resource |

The compiler picks the least restrictive trait the body allows. Every closure is `FnOnce`; closures that do not consume captures are also `FnMut`; those that do not mutate are also `Fn`.

```rust
fn apply_twice(f: impl Fn(i64) -> i64, x: i64) -> i64 { f(f(x)) }

fn make_counter(step: u32) -> impl FnMut() -> u32 {
    let mut total = 0;
    move || { total += step; total }    // `move` takes ownership of the captures
}
```

Use `move` when the closure must outlive the current scope: returned closures, threads and async tasks.

## The Iterator trait

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // plus about 75 provided methods
}
```

Implement `next` and you get every adapter. The example's `Fibonacci` is an infinite iterator in eight lines.

## Lazy adapters, eager consumers

```rust
let evens_squared: Vec<u64> = (1..=10)
    .filter(|n| n % 2 == 0)   // adapter: lazy
    .map(|n| n * n)           // adapter: lazy
    .collect();               // consumer: runs the pipeline
```

| Adapters (lazy) | Consumers (run it) |
| --- | --- |
| `map`, `filter`, `filter_map`, `flat_map` | `collect`, `sum`, `count` |
| `take`, `skip`, `step_by`, `take_while` | `fold`, `for_each` |
| `enumerate`, `zip`, `chain`, `rev` | `find`, `position`, `any`, `all` |
| `peekable`, `inspect`, `cloned`, `copied` | `min`, `max`, `max_by_key`, `last` |

An adapter chain with no consumer does nothing, and the compiler warns about it.

Compared with Java streams: no `.stream()` call, no boxing, and the whole chain is inlined into one loop. This is what "zero-cost abstraction" means.

## collect is generic over the target

```rust
let v: Vec<i32> = it.collect();
let set: HashSet<i32> = it.collect();
let map: BTreeMap<&str, u32> = pairs.collect();
let s: String = chars.collect();
let all: Result<Vec<i32>, ParseIntError> = strs.iter().map(|s| s.parse()).collect();
```

The last line is worth memorising: an iterator of `Result`s collects into a `Result` of a collection, stopping at the first error.

## Slices have their own helpers

`windows(2)` gives overlapping pairs, `chunks(3)` gives groups, `iter().partition(pred)` splits into two collections.

## Common compiler errors

- `E0282: type annotations needed`: tell `collect` what to build, with a type on the binding or `collect::<Vec<_>>()`.
- `E0373: closure may outlive the current function`: add `move`.
- A trait-bound error naming `DoubleEndedIterator`: `rev` needs an iterator that can run backwards. Reorder the adapters.

## Exercises

1. Compute the sum of squares of odd numbers below 1,000 with one iterator chain.
2. Implement an iterator `Countdown { from: u32 }` that yields `from, from-1, ..., 1`.
3. Parse `"3,x,5"` into `Result<Vec<u32>, _>` and print the error.
4. Using `orders` from the example, build a `BTreeMap<&str, Vec<u32>>` of amounts per customer.
5. Write `fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C`.

## Check yourself

- Why can `make_counter` not return `impl Fn() -> u32`?
- What happens when you write `v.iter().map(|x| x * 2);` and nothing else?

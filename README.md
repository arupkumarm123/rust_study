# Rust study lectures

Eighteen lectures that go from a first `cargo run` to async, unsafe and a small capstone library. Each lecture has notes with exercises and a runnable example. The notes compare Rust with Java where that helps.

## How to use this repository

1. Install Rust from [rustup.rs](https://rustup.rs). The code uses the 2024 edition, so Rust 1.85 or newer is required.
2. Read a lecture in `lectures/`.
3. Run its example and change it: `cargo run --example l03_ownership`.
4. Do the exercises at the end of the lecture. Put your solutions in `examples/` or a new `exercises/` folder.
5. Answer the "Check yourself" questions without looking at the notes.

```sh
cargo build --examples     # compile everything
cargo test                 # unit, integration and doc tests
cargo clippy --all-targets # lints
```

## Syllabus

### Part 1: Foundations

| # | Lecture | Example | Main ideas |
| --- | --- | --- | --- |
| 01 | [Toolchain, variables and types](lectures/01-basics.md) | `l01_basics` | Cargo, `let`, `mut`, shadowing, integers, overflow |
| 02 | [Functions and control flow](lectures/02-control-flow.md) | `l02_control_flow` | Expressions, `if`, `loop`, `for`, `match` |
| 03 | [Ownership](lectures/03-ownership.md) | `l03_ownership` | Moves, `Clone`, `Copy`, `Drop` |
| 04 | [Borrowing and slices](lectures/04-borrowing.md) | `l04_borrowing` | `&`, `&mut`, the borrow rules, `&str`, `&[T]` |
| 05 | [Structs, enums and pattern matching](lectures/05-structs-enums.md) | `l05_structs_enums` | `impl`, sum types, exhaustive `match`, `if let` |
| 06 | [Option, Result and error handling](lectures/06-error-handling.md) | `l06_errors` | `?`, error enums, combinators |
| 07 | [Collections and strings](lectures/07-collections-strings.md) | `l07_collections` | `Vec`, `String`, `HashMap`, `BTreeMap` |

### Part 2: Abstraction

| # | Lecture | Example | Main ideas |
| --- | --- | --- | --- |
| 08 | [Traits and generics](lectures/08-traits-generics.md) | `l08_traits_generics` | Traits, bounds, monomorphisation, derive |
| 09 | [Lifetimes](lectures/09-lifetimes.md) | `l09_lifetimes` | `'a`, elision, structs holding references |
| 10 | [Closures and iterators](lectures/10-closures-iterators.md) | `l10_closures_iterators` | `Fn` traits, lazy adapters, `collect` |
| 11 | [Modules, crates, Cargo and testing](lectures/11-modules-testing.md) | `l11_modules_testing` | Visibility, unit, integration and doc tests |
| 12 | [Smart pointers and interior mutability](lectures/12-smart-pointers.md) | `l12_smart_pointers` | `Box`, `Rc`, `RefCell`, `Weak`, `Cow` |

### Part 3: Concurrency

| # | Lecture | Example | Main ideas |
| --- | --- | --- | --- |
| 13 | [Threads and shared state](lectures/13-concurrency.md) | `l13_concurrency` | `Send`, `Sync`, `Arc<Mutex<T>>`, channels |
| 14 | [Async Rust with tokio](lectures/14-async.md) | `l14_async` | Futures, `join!`, `select!`, `spawn_blocking` |

### Part 4: Advanced

| # | Lecture | Example | Main ideas |
| --- | --- | --- | --- |
| 15 | [Advanced traits and type-level design](lectures/15-advanced-traits.md) | `l15_advanced_traits` | `dyn`, associated types, typestate, const generics |
| 16 | [Macros, unsafe Rust and FFI](lectures/16-macros-unsafe.md) | `l16_macros_unsafe` | `macro_rules!`, raw pointers, `extern "C"` |
| 17 | [Serialisation and canonical encoding](lectures/17-serde-canonical.md) | `l17_serde_canonical` | `serde`, tagged enums, canonical JSON, SHA-256 |
| 18 | [Capstone: a hash-chained log](lectures/18-capstone.md) | `l18_capstone` | Everything above in one small library |

## Suggested pace

| Week | Lectures | Focus |
| --- | --- | --- |
| 1 | 01 to 04 | Ownership and borrowing. Do not rush lectures 03 and 04. |
| 2 | 05 to 07 | Data modelling and errors |
| 3 | 08 to 10 | Traits, lifetimes, iterators |
| 4 | 11 to 12 | Project structure, tests, shared ownership |
| 5 | 13 to 14 | Threads, then async |
| 6 | 15 to 18 | Advanced features and the capstone |

Expect the first two weeks to involve a lot of compiler errors. Read each error in full: Rust's messages usually name the fix.

## Repository layout

```
Cargo.toml
lectures/        lecture notes, one Markdown file each
examples/        one runnable program per lecture
src/geometry.rs  library module for lecture 11
src/chainlog.rs  capstone library for lecture 18
tests/           integration tests
```

## Further reading

- [The Rust Programming Language](https://doc.rust-lang.org/book/), the official book
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings), small compiler-driven exercises
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/), for unsafe Rust
- [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- *Rust for Rustaceans* by Jon Gjengset, after you finish these lectures

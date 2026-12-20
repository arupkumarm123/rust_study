# Lecture 11: Modules, crates, Cargo and testing

**Goal:** organise code into modules and crates, control visibility, and write three kinds of tests.

**Example:** `cargo run --example l11_modules_testing` ([source](../examples/l11_modules_testing.rs))
**Library code:** [`src/geometry.rs`](../src/geometry.rs), [`tests/geometry_integration.rs`](../tests/geometry_integration.rs)
**Tests:** `cargo test geometry`

## Vocabulary

| Term | Meaning | Java counterpart |
| --- | --- | --- |
| Package | A directory with a `Cargo.toml` | A Maven module |
| Crate | One compilation unit: a library or a binary | A JAR |
| Module | A namespace inside a crate | A package |
| Workspace | Several packages sharing one lock file and `target/` | A multi-module build |

This repository is one package with a library crate (`src/lib.rs`), eighteen example binaries (`examples/`) and one integration test crate (`tests/`).

## Modules and files

```rust
// src/lib.rs
pub mod chainlog;   // loads src/chainlog.rs
pub mod geometry;   // loads src/geometry.rs
```

The module tree is declared in code with `mod`. A file is not part of the crate until some `mod` line names it. Modules can also be written inline: `mod report { ... }`.

## Visibility

Everything is private by default: private to its module and that module's children.

| Marker | Visible to |
| --- | --- |
| none | The current module and its descendants |
| `pub(crate)` | The whole crate |
| `pub(super)` | The parent module |
| `pub` | Everyone who can reach the parent |

Struct fields have their own visibility. `Rect` is `pub` with private fields, so outside code must go through `Rect::new`, which validates. This is how you protect an invariant.

## Paths and `use`

```rust
use rust_study::geometry::{self, Rect};
use rust_study::geometry::units::inches_to_cm;
```

`crate::` starts at the current crate's root, `super::` at the parent module, and a package name at an external crate.

## Dependencies

```toml
[dependencies]
sha2 = "0.10"            # means >=0.10.0, <0.11.0

[dev-dependencies]
tokio = { version = "1", features = ["full"] }   # tests and examples only
```

`Cargo.lock` pins exact versions. Commit it for applications. Cargo features are compile-time switches that enable optional code.

## Three kinds of tests

**Unit tests** sit in the same file and can reach private items:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_and_perimeter() {
        let r = Rect::new(2.0, 5.0).unwrap();
        assert_eq!(r.area(), 10.0);
    }
}
```

**Integration tests** are files in `tests/`. Each is a separate crate that sees only the public API.

**Doc tests** are the code blocks in `///` comments. `cargo test` compiles and runs them, so documentation examples cannot go stale.

Useful commands and attributes:

| Command or attribute | Effect |
| --- | --- |
| `cargo test name` | Run tests whose path contains `name` |
| `cargo test -- --nocapture` | Show `println!` output |
| `#[should_panic(expected = "...")]` | The test passes only if it panics |
| `#[ignore]` | Skip unless run with `--ignored` |
| A test returning `Result<(), E>` | Lets you use `?` inside the test |

## Tools worth adopting on day one

`cargo fmt`, `cargo clippy`, `cargo doc --open`, and `cargo check` on every save.

## Exercises

1. Add a `Circle` type to `geometry` with validation, unit tests and a doc test.
2. Mark `Rect::scale` as `pub(crate)` and see which test breaks. Why that one?
3. Add a `geometry::units::cm_to_inches` function with a round-trip test.
4. Split `geometry` into a directory: `src/geometry/mod.rs` and `src/geometry/units.rs`.

## Check yourself

- Why can unit tests call private functions and integration tests cannot?
- What is the difference between `[dependencies]` and `[dev-dependencies]`?

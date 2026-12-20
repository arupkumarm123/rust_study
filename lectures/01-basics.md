# Lecture 01: Toolchain, variables and types

**Goal:** install Rust, run a program with Cargo, and understand bindings, mutability, shadowing and the built-in types.

**Example:** `cargo run --example l01_basics` ([source](../examples/l01_basics.rs))

## The toolchain

| Tool | Job | Java counterpart |
| --- | --- | --- |
| `rustup` | Installs and updates toolchains | SDKMAN |
| `rustc` | Compiler | `javac` |
| `cargo` | Build, dependencies, test, run | Maven or Gradle |
| `rustfmt`, `clippy` | Formatter and linter | Spotless, Checkstyle |
| `rust-analyzer` | IDE language server | IntelliJ's engine |

Daily commands: `cargo new`, `cargo check` (type-check only, fast), `cargo run`, `cargo test`, `cargo fmt`, `cargo clippy`.

## Bindings are immutable by default

```rust
let x = 5;        // cannot be reassigned
let mut y = 10;   // can
y += x;
```

`let` is closer to Java's `final` than to a plain local. You opt in to mutation with `mut`.

## Shadowing

```rust
let input = "42";
let input: i32 = input.parse().expect("not a number");
```

A second `let` creates a new binding with the same name. The type can change. This replaces names like `inputStr` and `inputInt`.

## Scalar types

| Kind | Types | Notes |
| --- | --- | --- |
| Signed integers | `i8` `i16` `i32` `i64` `i128` `isize` | `i32` is the default |
| Unsigned integers | `u8` `u16` `u32` `u64` `u128` `usize` | `usize` indexes collections |
| Floats | `f32` `f64` | `f64` is the default |
| Boolean | `bool` | No truthiness: `if 1 {}` does not compile |
| Character | `char` | 4 bytes, one Unicode scalar value |

There are no implicit numeric conversions. `let a: i64 = some_i32;` is an error; write `some_i32 as i64` or `i64::from(some_i32)`.

## Overflow is explicit

Debug builds panic on overflow. Release builds wrap. When overflow is possible, say what you want:

```rust
small.checked_add(10)     // Option<u8>: None on overflow
small.wrapping_add(10)    // wraps around
small.saturating_add(10)  // clamps at the maximum
u8::try_from(300_i32)     // Err, where `300 as u8` silently gives 44
```

## Tuples, arrays and blocks

```rust
let point: (i32, f64) = (3, 4.5);
let (px, py) = point;          // destructuring
let grid = [0u8; 4];           // four zeros, length fixed at compile time
let area = { let w = 3; let h = 4; w * h };  // a block is an expression
```

## Common compiler errors

- `E0384: cannot assign twice to immutable variable`: add `mut`.
- `E0308: mismatched types`: add an explicit conversion.

## Exercises

1. Write a program that converts 98.6 °F to Celsius and prints it with one decimal place.
2. Declare a `u8` holding 200. Add 100 using `checked_add`, `wrapping_add` and `saturating_add`, and explain each result.
3. Take the tuple `("ledger", 3, true)` apart with destructuring and print each part.
4. Remove `mut` from `y` in the example and read the full compiler message, including the suggestion.

## Check yourself

- Why does Rust have both `as` and `try_from`?
- What is the difference between shadowing a binding and mutating it?

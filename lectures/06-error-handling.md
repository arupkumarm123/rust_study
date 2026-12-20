# Lecture 06: Option, Result and error handling

**Goal:** handle absence and failure with types instead of `null` and exceptions.

**Example:** `cargo run --example l06_errors` ([source](../examples/l06_errors.rs))

## Two enums replace null and exceptions

```rust
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

| Java | Rust |
| --- | --- |
| `null` | `Option<T>`: absence is in the type |
| Checked exception | `Result<T, E>`: failure is in the return type |
| `RuntimeException` for bugs | `panic!`: unrecoverable, unwinds the thread |
| `throw` | `return Err(e)` |
| `try { } catch { }` | `match` on the `Result`, or `?` to propagate |

A function that can fail says so in its signature. A caller cannot ignore the error by accident: an unused `Result` is a compiler warning.

## The `?` operator

```rust
fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let map = parse_lines(text)?;          // Err -> return it; Ok -> unwrap the value
    let port = number(&map, "port")?;
    Ok(Config { /* ... */ })
}
```

`?` means "on error, return early". It also converts the error with `From`, so one function can propagate several error types into its own.

## Combinators

```rust
map.get("name").map(|s| s.to_string()).unwrap_or_else(|| "unnamed".to_string());
line.split_once('=').ok_or_else(|| ConfigError::BadLine { /* ... */ })?;   // Option -> Result
raw.parse::<u64>().map_err(|source| ConfigError::BadNumber { key, source })?;
maybe.and_then(|s| s.parse::<i32>().ok()).map(|n| n * 2);
```

| Method | Use |
| --- | --- |
| `map` | Transform the success value |
| `map_err` | Transform the error |
| `and_then` | Chain a step that can itself fail |
| `ok_or`, `ok_or_else` | `Option` to `Result` |
| `ok` | `Result` to `Option`, dropping the error |
| `unwrap_or`, `unwrap_or_default` | Supply a fallback |

## Your own error type

```rust
#[derive(Debug)]
enum ConfigError {
    MissingKey(&'static str),
    BadLine { line: usize, text: String },
    BadNumber { key: &'static str, source: ParseIntError },
    OutOfRange { key: &'static str, value: u64 },
}
impl fmt::Display for ConfigError { /* human-readable message */ }
impl std::error::Error for ConfigError { /* source() exposes the cause */ }
```

An error enum lets callers `match` on the exact failure. The example writes `Display` and `Error` by hand so you see what is involved.

## Library or application?

| Context | Error type | Crate that removes the boilerplate |
| --- | --- | --- |
| Library | A specific enum per crate or module | `thiserror` |
| Application | One catch-all with context | `anyhow` |
| Quick script, `main` | `Box<dyn std::error::Error>` | none |

## When to panic

`unwrap()` and `expect("reason")` panic on `None` or `Err`. Use them in tests, examples, and where failure means a bug in your own code. Prefer `expect` because the message documents the assumption. Never use them on input from outside the program.

## Common compiler errors

- `E0277: the ? operator can only be used in a function that returns Result or Option`: change the return type.
- `E0277: ? couldn't convert the error`: add `map_err` or a `From` implementation.

## Exercises

1. Add a `timeout_ms` key that is optional and defaults to 5,000. Reject values above 60,000.
2. Implement `From<ParseIntError> for ConfigError` and see which `map_err` calls it removes. What information do you lose?
3. Write `fn average(values: &[f64]) -> Option<f64>` that returns `None` for an empty slice.
4. Write `fn parse_pair(s: &str) -> Result<(i32, i32), String>` for input such as `"3,4"`, using `?` twice.

## Check yourself

- What two things does `?` do?
- Why should a library return a specific error enum and not `Box<dyn Error>`?

# Lecture 05: Structs, enums and pattern matching

**Goal:** model data with structs and enums and take it apart with patterns.

**Example:** `cargo run --example l05_structs_enums` ([source](../examples/l05_structs_enums.rs))

## Structs and methods

```rust
#[derive(Debug, Clone, PartialEq)]
struct Account { id: u32, owner: String, balance_paise: i64 }

impl Account {
    fn new(id: u32, owner: &str) -> Self { /* ... */ }     // associated function
    fn balance_rupees(&self) -> f64 { /* ... */ }          // reads
    fn apply(&mut self, tx: &Transaction) { /* ... */ }    // mutates
}
```

- Data lives in the `struct`, behaviour in one or more `impl` blocks.
- There are no constructors. `new` is a convention.
- The receiver states the access the method needs: `&self`, `&mut self`, or `self` (consumes the value).
- `#[derive(...)]` generates trait implementations. `Debug` gives `{:?}` printing.

There is no inheritance. Reuse comes from composition and traits (lecture 08).

## Three struct shapes

```rust
struct Account { id: u32 }   // named fields
struct Paise(i64);           // tuple struct, often a "newtype"
struct Marker;               // unit struct, no data
```

A newtype such as `Paise(i64)` costs nothing at runtime and stops you passing rupees where paise are expected.

## Enums are sum types

```rust
enum Transaction {
    Deposit(i64),
    Withdraw(i64),
    Transfer { to: u32, amount: i64 },
    Close,
}
```

Each variant can carry different data. The closest Java feature is a sealed interface with record implementations. A Rust enum is one type, sized to its largest variant, with no heap allocation.

## Matching

```rust
match tx {
    Transaction::Deposit(a) if *a >= 100_000 => format!("large deposit of {a}"),
    Transaction::Deposit(a) => format!("deposit of {a}"),
    Transaction::Transfer { to, amount } => format!("transfer of {amount} to #{to}"),
    Transaction::Withdraw(a) => format!("withdrawal of {a}"),
    Transaction::Close => "close".to_string(),
}
```

Add a variant later and every `match` without a `_` arm stops compiling until you handle it. Avoid `_` on your own enums for that reason.

## Shorter forms

```rust
if let Some(Paise(p)) = parse_amount("1250") { /* one pattern */ }

let Ok(value) = text.parse::<i64>() else { return None; };   // let-else: bail out early

while let Some(top) = stack.pop() { /* loop while the pattern matches */ }

let Account { id, owner, .. } = &account;   // destructure in a let
```

## Design rule: make invalid states unrepresentable

Compare two models of a connection:

```rust
struct Conn { connected: bool, session: Option<String>, error: Option<String> }   // 8 combinations, most invalid

enum Conn { Idle, Connected { session: String }, Failed { error: String } }       // exactly 3 states
```

The enum cannot express "connected with an error and no session". Prefer it.

## Common compiler errors

- `E0004: non-exhaustive patterns`: a variant is not handled.
- `E0596: cannot borrow as mutable`: the method takes `&mut self` but the binding is not `mut`.

## Exercises

1. Add a `Transaction::Interest { rate_bps: u32 }` variant. Let the compiler show you every place to update.
2. Model a traffic light as an enum with a `next(self) -> Self` method.
3. Write `enum Shape { Circle(f64), Rect { w: f64, h: f64 } }` with an `area` method.
4. Rewrite `parse_amount` without `let else`, using `match`. Which version reads better?

## Check yourself

- When should a method take `self` by value?
- Why is a `_` arm risky on an enum you own?

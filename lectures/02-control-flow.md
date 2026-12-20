# Lecture 02: Functions and control flow

**Goal:** write functions and use `if`, `loop`, `while`, `for` and `match` as expressions.

**Example:** `cargo run --example l02_control_flow` ([source](../examples/l02_control_flow.rs))

## Functions

```rust
fn square(n: i64) -> i64 {
    n * n          // no semicolon: this is the return value
}
```

- Parameter and return types are mandatory. Inference works only inside a function body.
- The last expression without `;` is returned. `return` is for early exits.
- A function with no return type returns `()`, the unit type.

## Statements and expressions

Almost everything is an expression that produces a value. Adding `;` turns an expression into a statement and throws the value away. This is the cause of the common error "expected `i64`, found `()`": a stray semicolon on the last line.

## `if` is an expression

```rust
let label = if n < 0 { "negative" } else { "non-negative" };
```

There is no ternary operator because `if` already does the job. Both branches must have the same type.

## Three loops

```rust
let found = loop {                 // infinite until break; break can return a value
    attempts += 1;
    if square(attempts) > 50 { break attempts; }
};

while n != 1 { /* ... */ }         // condition-driven

for i in 1..=15 { /* ... */ }      // 1..15 excludes 15, 1..=15 includes it
```

`for` works on anything that implements `IntoIterator`. There is no C-style `for (int i = 0; ...)`.

Labels break out of nested loops: `'outer: for ... { break 'outer; }`.

## `match`

```rust
match code {
    200 => "ok",
    301 | 302 => "redirect",          // alternatives
    400..=499 => "client error",      // inclusive range
    c if c >= 500 => "server error",  // guard
    _ => "other",                     // catch-all
}
```

`match` is exhaustive: leave out a case and the program does not compile. That is the main difference from Java's classic `switch`, and it becomes very powerful with enums in lecture 05.

Matching on a tuple replaces nested `if` chains:

```rust
match (n % 3, n % 5) {
    (0, 0) => "FizzBuzz",
    (0, _) => "Fizz",
    (_, 0) => "Buzz",
    _ => "other",
}
```

## Common compiler errors

- `E0308: if and else have incompatible types`: make both branches return the same type.
- `E0004: non-exhaustive patterns`: add the missing arms or a `_` arm.

## Exercises

1. Write `fn gcd(a: u64, b: u64) -> u64` with a `while` loop.
2. Write `fn is_prime(n: u32) -> bool` and print the primes below 50 using a `for` loop.
3. Write `fn grade(score: u8) -> char` with `match` and ranges. Decide what scores above 100 should return.
4. Use `loop` with `break value` to find the smallest power of two greater than 1,000.

## Check yourself

- Why must both branches of an `if` expression have the same type?
- What does the compiler do if a `match` on a `u8` covers only `0..=100`?

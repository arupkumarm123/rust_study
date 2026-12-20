# Lecture 09: Lifetimes

**Goal:** read and write lifetime annotations, and know when you do not need them.

**Example:** `cargo run --example l09_lifetimes` ([source](../examples/l09_lifetimes.rs))

## What a lifetime is

Every reference is valid for some region of the program. That region is its lifetime. The compiler tracks lifetimes to guarantee that no reference outlives the value it points to.

An annotation such as `'a` does not change how long anything lives. It describes how the lifetimes of several references relate, so the compiler can check callers.

## When the compiler asks for one

```rust
fn longest(a: &str, b: &str) -> &str      // error[E0106]: missing lifetime specifier
```

The result borrows from `a` or from `b`, and the signature alone does not say which. Callers are checked against the signature only, never the body, so the signature must say:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

Read it as: "the result is valid for as long as **both** inputs are valid".

If only one input flows into the output, give only that one the shared lifetime:

```rust
fn after_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str>
```

## Elision: why most code has no annotations

The compiler fills in lifetimes using three rules:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, the output gets it.
3. If one parameter is `&self` or `&mut self`, the output gets the lifetime of `self`.

So `fn trim_key(line: &str) -> &str` needs nothing. You write annotations only when the rules leave the answer open.

## Structs that hold references

```rust
struct Cursor<'a> { rest: &'a str }

impl<'a> Cursor<'a> {
    fn next_token(&mut self) -> Option<&'a str> { /* ... */ }
}
```

`Cursor<'a>` cannot outlive the text it reads. Note the return type `&'a str`, not `&str`. With elision the token would borrow from the cursor. With `'a` it borrows from the original text, so tokens stay usable after the cursor is dropped. That is what makes zero-copy parsing work.

## `'static`

`&'static str` is a reference valid for the whole program. String literals have this type because they live in the binary.

A bound `T: 'static` means "`T` holds no borrowed data that could expire". Owned types such as `String` satisfy it. You will see it on `thread::spawn` and `tokio::spawn`, where the task may outlive the caller.

## Practical advice

- If lifetimes get painful, own the data: return `String`, store `String` in the struct. Cloning a few strings is rarely the bottleneck.
- Reach for a struct with a lifetime when you parse or view a large input and want to avoid copying.
- A struct with two or more lifetime parameters is a sign to step back and simplify.

## Common compiler errors

- `E0106: missing lifetime specifier`: add `'a`, or return an owned value.
- `E0597: borrowed value does not live long enough`: the owner dies before the reference. Move the owner to an outer scope.
- `E0515: cannot return reference to local variable`: return the owned value.

## Exercises

1. Write `fn first_and_rest<'a>(text: &'a str) -> (&'a str, &'a str)` that splits at the first space.
2. Uncomment the non-compiling block in the example. Read the error and its diagram.
3. Change `next_token` to return `Option<&str>` with elision. Find the code that stops compiling and explain why.
4. Write `struct Config<'a> { name: &'a str, port: u16 }` and a parser for `"name:port"`. Then write an owned version with `String`. Which would you ship?

## Check yourself

- Does `'a` extend the life of any value?
- Why are callers checked against the signature and not the function body?

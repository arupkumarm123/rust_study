# Lecture 03: Ownership

**Goal:** understand the one idea that makes Rust different. Every later lecture depends on this one.

**Example:** `cargo run --example l03_ownership` ([source](../examples/l03_ownership.rs))

## The three rules

1. Every value has exactly one owner.
2. When the owner goes out of scope, the value is dropped and its memory is freed.
3. Ownership can be moved to a new owner. The old owner can no longer be used.

There is no garbage collector and no manual `free`. The compiler inserts the cleanup at the end of the owner's scope.

## Coming from Java

In Java, `b = a` copies a reference and both names point to one object. The GC frees it later. In Rust, `let b = a;` moves the value. `a` is dead from that line on, and the compiler rejects any use of it.

| | Java | Rust |
| --- | --- | --- |
| `b = a` for objects | Two references, one object | Move: only `b` is valid |
| Freeing memory | GC, at some point | End of the owner's scope, exactly |
| Closing resources | `try-with-resources` | `Drop`, automatic |
| Aliasing bugs | Possible | Ruled out at compile time |

## Move

```rust
let a = String::from("ledger");
let b = a;            // move
// println!("{a}");   // error[E0382]: borrow of moved value: `a`
```

A `String` is three words on the stack (pointer, length, capacity) plus a heap buffer. The move copies the three words and invalidates `a`. The heap buffer is not copied.

## Clone and Copy

```rust
let c = b.clone();    // explicit deep copy; both remain valid
let n = 42;
let m = n;            // Copy: integers are duplicated, both remain valid
```

- `Clone` is an explicit, possibly expensive copy.
- `Copy` is an implicit bitwise copy for small stack-only types: integers, floats, `bool`, `char`, and tuples or arrays of those.
- A type that owns heap memory, such as `String` or `Vec`, is never `Copy`.

## Functions move too

```rust
fn consume(s: String) -> usize { s.len() }   // `s` is dropped at the closing brace

let len = consume(c);   // `c` moved into the function and is gone
```

Passing by value transfers ownership. Returning a value transfers it back. Lecture 04 shows how to lend a value instead.

## Drop

Values are dropped in reverse order of declaration. The example defines a `Noisy` type that prints when dropped, so you can watch the order. `drop(value)` ends a value's life early.

This is RAII: files, sockets, locks and transactions are released by `Drop`, with no `finally` block.

## Common compiler errors

- `E0382: use of moved value`: borrow with `&`, clone, or restructure so the value is used once.
- `E0507: cannot move out of index`: you tried to move an element out of a `Vec`. Borrow it, clone it, or use `into_iter()`.

## Exercises

1. Write `fn take_and_give(v: Vec<i32>) -> Vec<i32>` that pushes one element and returns the vector. Call it twice in a row.
2. Create a `String`, move it into a second variable, then try to print the first. Read the error and fix it in two different ways.
3. Add a third `Noisy` value to the example and predict the drop order before running it.
4. Which of these are `Copy`: `(i32, bool)`, `[u8; 16]`, `String`, `&str`, `Vec<u8>`? Check your answers with code.

## Check yourself

- Why is a move cheaper than a clone?
- Why can `String` not be `Copy`?
- What runs at the closing brace of a scope?

# Lecture 04: Borrowing and slices

**Goal:** lend values with references instead of moving them, and learn the rules the borrow checker enforces.

**Example:** `cargo run --example l04_borrowing` ([source](../examples/l04_borrowing.rs))

## References

```rust
fn word_count(text: &str) -> usize { /* reads */ }
fn append_suffix(text: &mut String, suffix: &str) { text.push_str(suffix); }

let mut title = String::from("agent state");
word_count(&title);                  // shared borrow
append_suffix(&mut title, " ledger"); // mutable borrow
```

A reference borrows a value without taking ownership. The owner keeps the value and is responsible for dropping it.

## The two rules

At any moment a value may have **either**

- any number of shared references `&T`, **or**
- exactly one mutable reference `&mut T`,

and a reference must never outlive the value it points to.

The slogan is "aliasing XOR mutation". Data races, iterator invalidation and use-after-free all need aliasing and mutation at once, so all three are compile errors.

```rust
let r = &title;
title.push('!');      // error[E0502]: cannot borrow `title` as mutable
println!("{r}");      // because it is also borrowed as immutable
```

Java's `ConcurrentModificationException` is the runtime version of this error.

## Borrows end at last use

```rust
let r1 = &title;
println!("{r1}");            // last use of r1
append_suffix(&mut title, "!");  // fine: r1 is no longer live
```

A borrow lasts until its last use, not until the end of the block. The feature is called non-lexical lifetimes.

## Slices

A slice is a borrowed view of a contiguous run of elements: a pointer and a length.

| Owned type | Slice type | Typical parameter |
| --- | --- | --- |
| `String` | `&str` | `fn f(s: &str)` |
| `Vec<T>` | `&[T]` | `fn f(v: &[T])` |
| `[T; N]` | `&[T]` | `fn f(v: &[T])` |

Prefer slice parameters. `&str` accepts a `&String`, a literal and a substring. `&String` accepts only the first.

```rust
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(i) => &text[..i],   // no allocation: a view into the caller's data
        None => text,
    }
}
```

## Two mutable borrows of one collection

`data[0]` and `data[1]` cannot both be borrowed mutably through indexing, because the compiler reasons about the whole `Vec`. Use `split_at_mut`, `swap`, or iterators such as `iter_mut` and `chunks_mut`.

## No dangling references

```rust
fn dangle() -> &String { let s = String::new(); &s }  // does not compile
```

`s` is dropped at the end of the function, so the reference would point at freed memory. Return the owned `String`.

## Choosing a parameter type

| You need to | Take |
| --- | --- |
| Read | `&T` or a slice |
| Modify in place | `&mut T` |
| Keep or consume the value | `T` |

## Common compiler errors

- `E0502`: shared and mutable borrow overlap. Shorten the shared borrow or reorder the code.
- `E0499`: two mutable borrows overlap.
- `E0106: missing lifetime specifier`: usually a function returning a reference to a local. Return an owned value.

## Exercises

1. Write `fn longest_word(text: &str) -> &str` without allocating.
2. Write `fn normalise(values: &mut [f64])` that divides each element by the maximum.
3. Write code that holds `&v[0]` and then calls `v.push(1)`. Explain why the compiler is right to reject it. Hint: think about reallocation.
4. Change `word_count` to take `&String` and call it with a string literal. Note the error, then change it back.

## Check yourself

- Why is "many readers or one writer" enough to prevent data races?
- What is physically inside a `&[T]`?

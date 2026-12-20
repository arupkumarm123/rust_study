# Lecture 16: Macros, unsafe Rust and FFI

**Goal:** read and write simple macros, and understand what `unsafe` allows and what it demands.

**Example:** `cargo run --example l16_macros_unsafe` ([source](../examples/l16_macros_unsafe.rs))

## Macros

A macro runs at compile time and produces code. The `!` marks a macro call: `println!`, `vec!`, `format!`, `assert_eq!`, `matches!`.

| Kind | Written as | Example |
| --- | --- | --- |
| Declarative | `macro_rules!` patterns | `vec![1, 2, 3]` |
| Derive | A separate proc-macro crate | `#[derive(Serialize)]` |
| Attribute | A separate proc-macro crate | `#[tokio::main]` |
| Function-like procedural | A separate proc-macro crate | `sqlx::query!(...)` |

## `macro_rules!`

```rust
macro_rules! map {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($key, $value); )*
        m
    }};
}
```

- `$key:expr` captures an expression. Other fragment types: `ident`, `ty`, `tt`, `pat`, `literal`, `block`.
- `$( ... ),*` matches zero or more repetitions separated by commas. `+` means one or more, `?` means optional.
- Macros are hygienic: a `let m` inside the macro cannot clash with a caller's `m`.

Macros can have several arms and call themselves (`max_of!`), and they can generate items such as structs and impls (`string_id!`).

**When to write one:** to remove repetition that functions and generics cannot, such as generating several similar types, or accepting a variable number of arguments. Try a function first. Macros are harder to read, debug and document.

`cargo expand` (a separate install) shows what a macro produces.

## Unsafe Rust

`unsafe` does not turn off the borrow checker. It unlocks five extra abilities:

1. Dereference a raw pointer (`*const T`, `*mut T`).
2. Call an `unsafe` function.
3. Access or modify a mutable static.
4. Implement an `unsafe` trait such as `Send`.
5. Access fields of a `union`.

Inside an `unsafe` block, **you** guarantee what the compiler normally proves. Breaking that guarantee is undefined behaviour.

## Safe wrapper, unsafe inside

```rust
fn split_at_mut_demo(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    assert!(mid <= values.len());
    let len = values.len();
    let ptr = values.as_mut_ptr();
    // SAFETY: `mid <= len`, so both ranges lie inside the slice and do not overlap.
    unsafe { (from_raw_parts_mut(ptr, mid), from_raw_parts_mut(ptr.add(mid), len - mid)) }
}
```

The borrow checker cannot see that the two halves are disjoint. The author can, proves it with the `assert!`, and exposes a safe function. Most of the standard library's collections are built this way.

Conventions that reviewers expect:

- A `// SAFETY:` comment on every `unsafe` block saying why it is sound.
- A `# Safety` doc section on every `unsafe fn` saying what the caller must guarantee.
- Keep unsafe code small and behind a safe API. Run `cargo miri test` to catch undefined behaviour.

## FFI

```rust
unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

let c_text = CString::new(text).ok()?;       // adds the NUL terminator
let n = unsafe { strlen(c_text.as_ptr()) };
```

The `extern` block is a promise about a foreign function's signature. The compiler cannot verify it, which is why the 2024 edition requires `unsafe extern`.

| Direction | Tool |
| --- | --- |
| Rust calls C | `bindgen` generates the declarations |
| Python calls Rust | `PyO3` and `maturin` |
| Java calls Rust | JNI through the `jni` crate |
| JavaScript calls Rust | `wasm-bindgen` |

## How much unsafe should you write?

Close to none. Application code and most libraries need zero `unsafe`. You should be able to read it, audit it, and recognise when a crate uses it well.

## Exercises

1. Write a `hashset!` macro modelled on `map!`.
2. Extend `string_id!` to also generate a `Display` implementation.
3. Write `min_of!` with the same recursive structure as `max_of!`.
4. Call C's `atoi` through FFI with a `CString`. What does it return for `"12abc"`, and why is `str::parse` better?
5. Pass `mid = 10` to `split_at_mut_demo` on a 5-element slice. What happens, and what would happen without the `assert!`?

## Check yourself

- Name the five abilities that `unsafe` unlocks.
- What makes a function with an `unsafe` block safe to call?

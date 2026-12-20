# Lecture 08: Traits and generics

**Goal:** define shared behaviour with traits and write code that works for many types.

**Example:** `cargo run --example l08_traits_generics` ([source](../examples/l08_traits_generics.rs))

## Traits

```rust
trait Store {
    fn put(&mut self, key: &str, value: Vec<u8>);
    fn get(&self, key: &str) -> Option<&[u8]>;

    fn contains(&self, key: &str) -> bool {   // default method
        self.get(key).is_some()
    }
}

impl Store for MemStore { /* put and get */ }
```

A trait is like a Java interface with default methods. Three differences matter:

1. **Implement anywhere.** You can implement your trait for a type you did not write, such as `i32` or `Vec<T>`.
2. **No inheritance.** Types do not extend other types. They implement traits and contain other types.
3. **Static by default.** Generic code is compiled per concrete type, so trait calls are usually direct calls.

The orphan rule limits point 1: either the trait or the type must be defined in your crate.

## Generics and bounds

```rust
fn seed<S: Store>(store: &mut S, keys: &[&str]) { /* ... */ }

fn report(store: &impl Store, key: &str) -> String { /* same idea, shorter */ }

fn largest<T>(items: &[T]) -> Option<&T>
where
    T: PartialOrd,
{ /* ... */ }
```

A bound such as `T: PartialOrd` states what the function needs from `T`. Without it, `item > best` does not compile, because the compiler checks the generic body once, for all possible `T`.

## Monomorphisation

For each concrete type used, the compiler generates a specialised copy of the generic function. Java erases generics and boxes values; Rust does neither. The cost is larger binaries and longer compiles. The benefit is that `Vec<u8>` stores bytes, not pointers to boxed bytes.

## Generic structs and conditional methods

```rust
struct Versioned<T> { version: u64, value: T }

impl<T> Versioned<T> { fn new(value: T) -> Self { /* ... */ } }           // for every T
impl<T: Display> Versioned<T> { fn label(&self) -> String { /* ... */ } } // only when T: Display
```

## Traits from the standard library

| Trait | Gives you | Derivable |
| --- | --- | --- |
| `Debug` | `{:?}` formatting | Yes |
| `Display` | `{}` formatting, `to_string()` | No |
| `Clone`, `Copy` | Duplication | Yes |
| `PartialEq`, `Eq` | `==` | Yes |
| `PartialOrd`, `Ord` | `<`, sorting | Yes |
| `Hash` | Use as a `HashMap` key | Yes |
| `Default` | `T::default()` | Yes |
| `From`, `Into` | Conversions | No |

Derive what you can. `#[derive(Debug, Clone, PartialEq)]` belongs on most data types.

`f64` is `PartialOrd` but not `Ord`, because `NaN` compares false with everything. That is why you cannot call `.sort()` on a `Vec<f64>`.

## Static and dynamic dispatch

| | `fn f<S: Store>(s: &S)` | `fn f(s: &dyn Store)` |
| --- | --- | --- |
| Resolved | At compile time | At run time through a vtable |
| Speed | Direct call, can inline | One indirect call |
| Mixed types in one `Vec` | No | Yes |

Start with generics. Lecture 15 covers `dyn`.

## Common compiler errors

- `E0277: the trait bound T: X is not satisfied`: add the bound, or implement the trait.
- `E0369: binary operation > cannot be applied to type T`: add `T: PartialOrd`.
- `E0117`: orphan rule. Wrap the foreign type in a newtype.

## Exercises

1. Add a `delete(&mut self, key: &str) -> bool` method to `Store` and implement it for both stores.
2. Write a `ReadOnly<S: Store>` wrapper whose `put` does nothing. Does `seed` accept it?
3. Write `fn smallest<T: PartialOrd + Copy>(items: &[T]) -> Option<T>`.
4. Implement `Display` for `Account` from lecture 05.

## Check yourself

- What does the compiler generate for `seed::<MemStore>` and `seed::<CountingStore>`?
- Why can you implement your own trait for `String` but not `Display` for `Vec<T>`?

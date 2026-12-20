# Lecture 15: Advanced traits and type-level design

**Goal:** use trait objects, associated types, conversions, typestate and const generics to encode rules in types.

**Example:** `cargo run --example l15_advanced_traits` ([source](../examples/l15_advanced_traits.rs))

## Trait objects

```rust
let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
let total: f64 = shapes.iter().map(|s| s.area()).sum();
```

`dyn Shape` is a type whose concrete identity is known only at run time. A `Box<dyn Shape>` is two pointers: one to the data, one to a vtable. This is how Java interfaces always work; in Rust you ask for it.

Use `dyn` for collections of mixed types, plugin points, and to cut compile time or binary size. Use generics everywhere else.

A trait can be used as `dyn` only if it is dyn-compatible: no generic methods, and no methods returning `Self`.

## Associated types

```rust
trait Codec {
    type Item;
    type Error: Display;
    fn decode(&self, raw: &str) -> Result<Self::Item, Self::Error>;
}
```

| | Associated type | Generic parameter |
| --- | --- | --- |
| Chosen by | The implementor | The caller |
| Impls per type | One | Many |
| Example | `Iterator::Item` | `From<T>` |

Ask: "can one type sensibly implement this trait more than once?" If not, use an associated type.

## Operator overloading

```rust
impl Add for Paise {
    type Output = Paise;
    fn add(self, rhs: Paise) -> Paise { Paise(self.0 + rhs.0) }
}
```

Operators are traits in `std::ops`. `Paise + Paise` compiles; `Paise + Rupees` does not unless you implement it. That is the point of the newtype.

## Conversions

| Trait | Use for | Call site |
| --- | --- | --- |
| `From<T>` | Cannot fail | `Target::from(x)` or `x.into()` |
| `TryFrom<T>` | May fail | `Target::try_from(x)?` |
| `FromStr` | Parsing text | `"...".parse::<Target>()?` |
| `AsRef<T>` | Cheap borrowed view | `fn f(p: impl AsRef<Path>)` |

Implement `From`; you get `Into` for free. A validating constructor expressed as `TryFrom` gives "parse, don't validate": once you hold an `IntentId`, it is known to be valid.

## Typestate

```rust
struct Approval<State> { draft_hash: String, _state: PhantomData<State> }

impl Approval<Disabled> {
    fn enable(self) -> Approval<Enabled> { /* consumes the disabled value */ }
}

fn post(approval: &Approval<Enabled>) -> String { /* ... */ }
```

The state is a type parameter. `post` cannot be called with a disabled approval, and `enable` consumes the old value so it cannot be reused. `PhantomData` is zero-sized, so this costs nothing at run time.

Use typestate for builders and protocols with a few states. Do not use it when the state is decided at run time, for example when it is read from a file. Then an enum is the right tool.

## Const generics

```rust
struct Digest<const N: usize>([u8; N]);
```

`Digest<32>` and `Digest<20>` are different types, so a SHA-256 value cannot be passed where a SHA-1 value is expected.

## Blanket implementations

```rust
impl<T: Display> Describe for T { /* ... */ }
```

One `impl` covers every type that meets the bound. The standard library uses this to give every `Display` type a `to_string` method.

## Exercises

1. Add `Triangle` to the shapes and sort the `Vec<Box<dyn Shape>>` by area.
2. Implement `Sub` and `Neg` for `Paise`, and `Sum` so that `iter().sum::<Paise>()` works.
3. Add a third state `Posted` to `Approval` so that an approval can be posted only once.
4. Implement `TryFrom<&str>` for a `Sha256Hex` newtype that accepts exactly 64 lower-case hex characters.
5. Write a JSON-lines `Codec` whose `Item` is `Vec<String>`.

## Check yourself

- What are the two pointers in a `Box<dyn Trait>`?
- Why does `enable` take `self` and not `&self`?
- When is typestate the wrong tool?

# Lecture 12: Smart pointers and interior mutability

**Goal:** know when single ownership is not enough and which tool to reach for.

**Example:** `cargo run --example l12_smart_pointers` ([source](../examples/l12_smart_pointers.rs))

## The toolbox

| Type | Ownership | Mutation | Threads | Use for |
| --- | --- | --- | --- | --- |
| `Box<T>` | Single | Normal rules | Yes | Heap allocation, recursive types, `dyn Trait` |
| `Rc<T>` | Shared, counted | Read-only | No | Shared data in one thread |
| `Arc<T>` | Shared, atomic count | Read-only | Yes | Shared data across threads |
| `Cell<T>` | Single | Through `&self`, by copying | No | Small `Copy` fields |
| `RefCell<T>` | Single | Through `&self`, checked at run time | No | Mutating behind a shared reference |
| `Weak<T>` | None | | Matches `Rc` or `Arc` | Back-references without cycles |
| `Cow<'a, T>` | Borrowed or owned | Clone on write | Yes | Avoiding allocation in the common case |

In Java every object reference behaves like a garbage-collected `Arc` with unrestricted mutation. Rust makes you pick the weakest tool that works.

## Box

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
}
```

Without `Box`, `Expr` would contain itself and have infinite size. A `Box` is a pointer, so the size is known.

## Rc: shared ownership

```rust
let shared = Rc::new(String::from("shared config"));
let a = Rc::clone(&shared);     // increments a counter; no deep copy
Rc::strong_count(&shared)       // 2
```

The value is dropped when the last `Rc` goes away. `Rc` gives only shared access, so the contents are read-only.

## RefCell: borrow checking at run time

```rust
let ledger = Rc::new(RefCell::new(vec![1, 2]));
ledger.borrow_mut().push(3);     // exclusive access, checked when it runs
let reading = ledger.borrow();
ledger.borrow_mut();             // PANIC: already borrowed
```

`RefCell` enforces the same "many readers or one writer" rule, but at run time. A violation is a panic, not a compile error. `try_borrow_mut` returns a `Result` instead.

`Rc<RefCell<T>>` is the single-threaded pattern for shared mutable state. Its thread-safe cousin is `Arc<Mutex<T>>` (lecture 13).

## Weak: breaking cycles

Reference counting cannot free a cycle. In a tree where children point to parents, make the parent link `Weak`:

```rust
struct Node {
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
leaf.parent.borrow().upgrade()   // Option<Rc<Node>>: None if the parent is gone
```

## Deref and Drop

Smart pointers work like references because they implement `Deref`. That is why you can call `String` methods on a `Box<String>` and `f64` methods on the example's `Meters`. `Drop` runs the cleanup.

## Cow

```rust
fn normalise(key: &str) -> Cow<'_, str> {
    if needs_change(key) { Cow::Owned(key.to_ascii_lowercase()) } else { Cow::Borrowed(key) }
}
```

The common case returns the input with no allocation. Only the rare case pays.

## A warning

Heavy use of `Rc<RefCell<T>>` usually means an object graph was ported from Java or Python. Before reaching for it, try:

1. A tree with plain ownership: parents own children.
2. Indices into a `Vec` instead of pointers.
3. Passing `&mut` down the call chain.

## Exercises

1. Add `Neg(Box<Expr>)` and `Div` to `Expr`. Make `eval` return `Result` to handle division by zero.
2. Build a shared counter with `Rc<Cell<u32>>` used from three closures.
3. Create a reference cycle with two `Rc<RefCell<...>>` nodes and show with `strong_count` that nothing is freed. Fix it with `Weak`.
4. Write `fn escape_html(s: &str) -> Cow<'_, str>` that allocates only when `s` contains `<`, `>` or `&`.

## Check yourself

- What does `Rc::clone` copy?
- What is the cost of moving a borrow check from compile time to run time?

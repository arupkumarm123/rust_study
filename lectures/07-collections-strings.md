# Lecture 07: Collections and strings

**Goal:** use the standard collections and understand why Rust has two string types.

**Example:** `cargo run --example l07_collections` ([source](../examples/l07_collections.rs))

## The collections

| Rust | Java | Use when |
| --- | --- | --- |
| `Vec<T>` | `ArrayList<T>` | Default sequence |
| `VecDeque<T>` | `ArrayDeque<T>` | Queue, push and pop at both ends |
| `HashMap<K, V>` | `HashMap<K, V>` | Fast lookup, order does not matter |
| `BTreeMap<K, V>` | `TreeMap<K, V>` | Sorted keys, range queries, deterministic order |
| `HashSet<T>`, `BTreeSet<T>` | `HashSet`, `TreeSet` | Membership |
| `BinaryHeap<T>` | `PriorityQueue<T>` | Priority queue |

Collections own their elements. Dropping the collection drops the elements.

## Vec

```rust
let mut scores = Vec::with_capacity(4);
scores.extend([72, 91, 55]);
scores.push(88);
scores.sort_unstable();
scores.retain(|s| *s >= 60);
scores.get(9)      // Option<&i32>: None when out of range
scores[9]          // panics when out of range
```

Use `get` when the index comes from outside your own logic.

## String and &str

| | `String` | `&str` |
| --- | --- | --- |
| Ownership | Owns a heap buffer | Borrows bytes owned elsewhere |
| Growable | Yes | No |
| Java analogy | `StringBuilder` | A read-only view |

Both are always valid UTF-8. That has consequences:

```rust
let s = String::from("naïve café");
s.len()            // 12: bytes
s.chars().count()  // 10: Unicode scalar values
// s[0]            // does not compile: indexing by integer is not defined
s.chars().next()   // Some('n')
&s[0..2]           // byte range; panics if it splits a character
```

Java's `String` is UTF-16 and `charAt` returns a code unit, which silently breaks on characters outside the basic plane. Rust makes you choose bytes or characters.

Conversions you will use daily: `"lit".to_string()`, `String::from("lit")`, `&owned` or `owned.as_str()` for `&str`, `format!("{a}-{b}")` to build a new `String`.

## HashMap and the entry API

```rust
let mut counts: HashMap<&str, u32> = HashMap::new();
for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```

`entry` does one lookup where `containsKey` plus `put` does two, and it avoids borrowing the map twice.

`counts["the"]` panics on a missing key. `counts.get("the")` returns an `Option`.

## BTreeMap for determinism

`HashMap` iteration order is random per process. If output order matters, for example when hashing or serialising, use `BTreeMap`. Lecture 17 relies on this for canonical JSON.

## Three ways to iterate

```rust
for n in &names      { /* n: &String      borrows       */ }
for n in &mut names  { /* n: &mut String  mutates       */ }
for n in names       { /* n: String       consumes Vec  */ }
```

These are `iter()`, `iter_mut()` and `into_iter()`.

## Common compiler errors

- `E0277: the type str cannot be indexed by integer`: use `chars()`, `bytes()` or a byte range.
- `E0382` after a `for` loop: the loop consumed the collection. Iterate over `&collection`.

## Exercises

1. Count character frequencies in a sentence with a `BTreeMap<char, usize>` and print them in order.
2. Write `fn dedup_keep_order(items: &[String]) -> Vec<String>` using a `HashSet` to track what was seen.
3. Reverse a string correctly for non-ASCII input such as `"café"`.
4. Group words by length into a `HashMap<usize, Vec<&str>>` using `entry().or_default()`.

## Check yourself

- Why is `s.len()` not the number of characters?
- When would you pick `BTreeMap` over `HashMap` despite the slower lookup?

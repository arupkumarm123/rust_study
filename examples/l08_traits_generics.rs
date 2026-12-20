//! Lecture 08: traits, generics, trait bounds and derive.
//! Run with: cargo run --example l08_traits_generics

use std::collections::HashMap;
use std::fmt::{self, Debug, Display};

/// A trait is a set of methods a type promises to provide.
trait Store {
    fn put(&mut self, key: &str, value: Vec<u8>);
    fn get(&self, key: &str) -> Option<&[u8]>;

    /// Default method: implementors get it for free and may override it.
    fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
}

#[derive(Default)]
struct MemStore {
    items: HashMap<String, Vec<u8>>,
}

impl Store for MemStore {
    fn put(&mut self, key: &str, value: Vec<u8>) {
        self.items.insert(key.to_string(), value);
    }
    fn get(&self, key: &str) -> Option<&[u8]> {
        self.items.get(key).map(|v| v.as_slice())
    }
}

/// A store that counts reads. Same trait, different behaviour.
#[derive(Default)]
struct CountingStore {
    inner: MemStore,
    writes: usize,
}

impl Store for CountingStore {
    fn put(&mut self, key: &str, value: Vec<u8>) {
        self.writes += 1;
        self.inner.put(key, value);
    }
    fn get(&self, key: &str) -> Option<&[u8]> {
        self.inner.get(key)
    }
}

/// Generic function. The compiler emits one copy per concrete `S` (monomorphisation),
/// so the call is resolved at compile time with no virtual dispatch.
fn seed<S: Store>(store: &mut S, keys: &[&str]) {
    for key in keys {
        store.put(key, key.as_bytes().to_vec());
    }
}

/// `impl Trait` in argument position is shorthand for a generic parameter.
fn report(store: &impl Store, key: &str) -> String {
    match store.get(key) {
        Some(bytes) => format!("{key} -> {} bytes", bytes.len()),
        None => format!("{key} -> absent"),
    }
}

/// Bounds can be combined, and `where` keeps long signatures readable.
fn largest<T>(items: &[T]) -> Option<&T>
where
    T: PartialOrd,
{
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// Generic struct with a derive. The derive adds `T: Debug` etc. as needed.
#[derive(Debug, Clone, PartialEq)]
struct Versioned<T> {
    version: u64,
    value: T,
}

impl<T> Versioned<T> {
    fn new(value: T) -> Self {
        Self { version: 1, value }
    }
    fn bump(self, value: T) -> Self {
        Self {
            version: self.version + 1,
            value,
        }
    }
}

/// Methods that exist only when `T` meets a bound.
impl<T: Display> Versioned<T> {
    fn label(&self) -> String {
        format!("v{}:{}", self.version, self.value)
    }
}

/// Implementing a standard trait for your own type.
impl<T: Debug> Display for Versioned<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}@{}", self.value, self.version)
    }
}

fn main() {
    let mut plain = MemStore::default();
    let mut counted = CountingStore::default();
    seed(&mut plain, &["head", "rev/1"]);
    seed(&mut counted, &["head", "rev/1", "rev/2"]);
    println!("{} | {}", report(&plain, "head"), report(&plain, "rev/9"));
    println!(
        "counted writes = {}, contains rev/2 = {}",
        counted.writes,
        counted.contains("rev/2")
    );

    println!(
        "{:?} {:?}",
        largest(&[3, 9, 4]),
        largest(&["pear", "apple"])
    );
    println!("{:?}", largest::<f64>(&[]));

    let v = Versioned::new("draft").bump("final");
    println!("{} | {} | {:?}", v.label(), v, v == v.clone());
}

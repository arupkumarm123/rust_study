# Lecture 18: Capstone, a hash-chained append-only log

**Goal:** combine ownership, traits, generics, error enums, iterators and tests in one small library.

**Example:** `cargo run --example l18_capstone` ([source](../examples/l18_capstone.rs))
**Library code:** [`src/chainlog.rs`](../src/chainlog.rs)
**Tests:** `cargo test chainlog`

## The problem

Build a log where

1. entries can only be appended,
2. changing any past entry is detectable, and
3. two writers cannot silently overwrite each other.

## The design

Each entry stores the SHA-256 of the entry before it. The hash of the newest entry is the **head**. Changing entry 2 changes its hash, which no longer matches the parent hash stored in entry 3, so verification fails at entry 3.

```
entry 1: parent = 000…000   payload = "set status=draft"   hash = 05d6…
entry 2: parent = 05d6…     payload = "set owner=arup"     hash = 8eb0…
entry 3: parent = 8eb0…     payload = "set status=ready"   hash = d8ec…   <- head
```

Appends are conditional: the caller passes the head it last saw. If the head has moved, the append fails with `Conflict`. This is optimistic concurrency, the same idea as compare-and-swap or an HTTP `If-Match` header.

## Where each lecture shows up

| Code | Concept | Lecture |
| --- | --- | --- |
| `enum LogError` with `Display` and `Error` | Typed errors, `?` | 06 |
| `trait Store` with a default `is_empty` | Traits | 08 |
| `ChainLog<S: Store>` | Generics, static dispatch | 08 |
| `fn read(&self, index) -> Option<&[u8]>` | Borrowed slices, elided lifetimes | 04, 09 |
| `fn into_store(self) -> S` | Consuming `self` | 03, 05 |
| `entries()` returning `impl Iterator + '_` | Lazy iterators that borrow | 09, 10 |
| `collect::<Result<Vec<_>, _>>()` | Collecting fallible items | 10 |
| `#[cfg(test)] mod tests` | Unit tests | 11 |
| `Entry::encode` | Deterministic bytes | 17 |

## Reading the core method

```rust
pub fn append(&mut self, expected: &Head, payload: &str) -> Result<Head, LogError> {
    let actual = self.head();
    if *expected != actual {
        return Err(LogError::Conflict { expected: expected.clone(), actual });
    }
    let entry = Entry { index: actual.index + 1, prev_hash: actual.hash, payload: payload.to_string() };
    let bytes = entry.encode();
    let hash = sha256_hex(&bytes);
    let index = self.store.push(bytes);
    Ok(Head { index, hash })
}
```

- `&mut self` means the compiler guarantees one writer at a time within a process. The check and the write cannot interleave with another append on the same `ChainLog`.
- `actual.hash` is moved into the entry. No clone is needed because `actual` is not used again.
- `bytes` is moved into the store after hashing. The order matters: hash first, then give the bytes away.

## What the tests pin down

- An empty log has the genesis head.
- Each entry's parent hash equals the hash of the previous entry's bytes.
- A stale head gives `Conflict` and writes nothing.
- Equal payloads in equal order give equal heads; a different order gives a different head.
- A forged entry is detected at the next index.
- Payloads may contain newlines.

## Limits of this design

Be clear about what the capstone does not give you:

- **Tamper evidence, not tamper proofing.** Someone who can rewrite every entry can build a new consistent chain. Detecting that needs a head stored somewhere the attacker cannot reach, or signatures.
- **One process.** `&mut self` protects in-process writers only. Several processes need a store with an atomic conditional write.
- **Verification is linear.** `verify` reads the whole log. Long logs need checkpoints.
- **No durability.** `MemStore` loses everything on exit.

## Extensions

1. **File store.** Implement `Store` for a directory with one file per entry. Create files with `OpenOptions::new().write(true).create_new(true)` so an existing entry is never overwritten.
2. **Structured payloads.** Replace `String` payloads with the canonical `Value` from lecture 17.
3. **Idempotent appends.** Give each append a caller-chosen ID and reject a reused ID.
4. **Thread safety.** Wrap the log in `Arc<Mutex<...>>`, append from eight threads with retries on `Conflict`, and assert the chain verifies.
5. **Async service.** Expose `append` and `verify` over HTTP with `axum`, calling the sync log through `spawn_blocking`.
6. **Property tests.** With the `proptest` crate, assert that any sequence of appends verifies and that flipping any single byte makes verification fail.
7. **Checkpoints.** Let `verify` start from a trusted `(index, hash)` pair.

## Check yourself

- Why does tampering with entry 2 show up as an error at entry 3?
- What does `&mut self` on `append` guarantee, and what does it not guarantee?
- Why is the SHA-256 computed before `self.store.push(bytes)`?

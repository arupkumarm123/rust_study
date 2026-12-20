//! Lecture 18 capstone: drive the hash-chained log from `src/chainlog.rs`.
//! Run with: cargo run --example l18_capstone
//! Test with: cargo test chainlog

use rust_study::chainlog::{ChainLog, Entry, LogError, MemStore};

fn main() -> Result<(), LogError> {
    let mut log = ChainLog::new(MemStore::default());

    // Append three entries, each conditional on the head we just saw.
    let mut head = log.head();
    for payload in ["set status=draft", "set owner=arup", "set status=ready"] {
        head = log.append(&head, payload)?;
        println!("appended #{} {}…", head.index, &head.hash[..12]);
    }

    // A writer holding an old head gets a conflict instead of overwriting.
    let stale = log.get(1).map(|_| rust_study::chainlog::Head::genesis())?;
    match log.append(&stale, "set status=hacked") {
        Err(err @ LogError::Conflict { .. }) => println!("rejected: {err}"),
        other => println!("unexpected: {other:?}"),
    }

    // Read everything back. `collect` turns an iterator of Results into a Result of Vec.
    let entries: Vec<Entry> = log.entries().collect::<Result<_, _>>()?;
    for e in &entries {
        println!(
            "#{} parent={}… payload={:?}",
            e.index,
            &e.prev_hash[..8],
            e.payload
        );
    }
    println!("verified head = #{}", log.verify()?.index);

    // Simulate tampering with stored bytes: rewrite entry 2 with a valid-looking forgery.
    let forged = Entry {
        payload: "set owner=mallory".to_string(),
        ..entries[1].clone()
    };
    log.store_mut().blobs[1] = forged.encode();
    match log.verify() {
        Err(err) => println!("tamper detected: {err}"),
        Ok(head) => println!("tamper missed at #{}", head.index),
    }
    Ok(())
}

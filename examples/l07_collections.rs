//! Lecture 07: Vec, String and &str, HashMap, BTreeMap, HashSet, VecDeque.
//! Run with: cargo run --example l07_collections

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn main() {
    // --- Vec<T>: growable array, owns its elements ---
    let mut scores = Vec::with_capacity(4);
    scores.extend([72, 91, 55]);
    scores.push(88);
    scores.sort_unstable();
    scores.retain(|s| *s >= 60);
    println!(
        "{scores:?} first={:?} get(9)={:?}",
        scores.first(),
        scores.get(9)
    );
    // scores[9] would panic; `get` returns Option instead.

    // --- String and &str ---
    // String: owned, growable, always valid UTF-8. &str: borrowed view into UTF-8 bytes.
    let mut s = String::from("naïve");
    s.push_str(" café");
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());
    // Indexing by integer is not allowed because a char may span several bytes.
    println!("first char = {:?}", s.chars().next());
    println!(
        "upper = {}, replaced = {}",
        s.to_uppercase(),
        s.replace("café", "tea")
    );
    println!("as bytes = {:?}", &s.as_bytes()[..4]);
    let parts: Vec<&str> = "a,b,,c".split(',').collect();
    println!("{parts:?} joined = {}", parts.join("|"));
    let owned: String = format!("{}-{}", parts[0], parts[1]); // format! allocates a String
    println!("{owned}");

    // --- HashMap<K, V>: unordered, O(1) average ---
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1; // entry API: one lookup, no double hashing
    }
    println!("the = {}, cat = {:?}", counts["the"], counts.get("cat"));

    // --- BTreeMap<K, V>: sorted by key, so iteration order is deterministic ---
    let sorted: BTreeMap<&str, u32> = counts.iter().map(|(k, v)| (*k, *v)).collect();
    let line: Vec<String> = sorted.iter().map(|(k, v)| format!("{k}:{v}")).collect();
    println!("{}", line.join(" "));
    // Range queries come for free on a sorted map.
    let d_to_m: Vec<&&str> = sorted.range("d".."m").map(|(k, _)| k).collect();
    println!("keys in [d, m): {d_to_m:?}");

    // --- HashSet<T> ---
    let a: HashSet<u32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<u32> = [3, 4, 5].into_iter().collect();
    let mut common: Vec<_> = a.intersection(&b).copied().collect();
    common.sort();
    println!("intersection = {common:?}");

    // --- VecDeque<T>: ring buffer, cheap push and pop at both ends ---
    let mut queue: VecDeque<&str> = VecDeque::new();
    queue.push_back("first");
    queue.push_back("second");
    queue.push_front("urgent");
    while let Some(job) = queue.pop_front() {
        print!("{job} ");
    }
    println!();

    // --- Three ways to iterate a collection ---
    let names = vec![String::from("x"), String::from("y")];
    for n in &names {
        print!("{n} "); // borrows each element: &String
    }
    let mut names = names;
    for n in &mut names {
        n.push('!'); // mutable borrow: &mut String
    }
    for n in names {
        print!("{n} "); // consumes the Vec: String
    }
    println!();
}

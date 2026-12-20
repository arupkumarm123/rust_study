//! Lecture 10: closures and iterators.
//! Run with: cargo run --example l10_closures_iterators

use std::collections::BTreeMap;

/// Accepts anything callable as `Fn(i64) -> i64`: a closure or a plain function.
fn apply_twice(f: impl Fn(i64) -> i64, x: i64) -> i64 {
    f(f(x))
}

/// Returning a closure. `move` makes it own `step` so it can outlive this call.
fn make_counter(step: u32) -> impl FnMut() -> u32 {
    let mut total = 0;
    move || {
        total += step;
        total
    }
}

/// FnOnce: may be called a single time because it consumes what it captured.
fn run_once(f: impl FnOnce() -> String) -> String {
    f()
}

/// Your own iterator: implement `next` and every adapter comes for free.
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let value = self.a;
        self.a = self.b;
        self.b += value;
        Some(value)
    }
}

#[derive(Debug)]
struct Order {
    customer: &'static str,
    amount: u32,
    paid: bool,
}

fn main() {
    // Closures capture their environment: by reference, by mutable reference, or by value.
    let offset = 10;
    let add = |x| x + offset; // borrows `offset` -> Fn
    println!("{}", apply_twice(add, 1));

    let mut next = make_counter(5); // FnMut: has state
    println!("{} {} {}", next(), next(), next());

    let name = String::from("ledger");
    println!("{}", run_once(move || name + "-v1")); // consumes `name` -> FnOnce

    // Iterators are lazy. Nothing below runs until `collect`.
    let evens_squared: Vec<u64> = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect();
    println!("{evens_squared:?}");

    // Infinite iterators are fine because of laziness.
    let fib: Vec<u64> = Fibonacci { a: 0, b: 1 }
        .skip(5)
        .step_by(2)
        .take(5)
        .collect();
    println!("{fib:?}");
    let first_big = Fibonacci { a: 0, b: 1 }.find(|n| *n > 1_000);
    println!("{first_big:?}");

    let orders = [
        Order {
            customer: "asha",
            amount: 400,
            paid: true,
        },
        Order {
            customer: "ravi",
            amount: 150,
            paid: false,
        },
        Order {
            customer: "asha",
            amount: 250,
            paid: true,
        },
        Order {
            customer: "meera",
            amount: 900,
            paid: true,
        },
    ];

    // Consumers: sum, count, any, all, max_by_key, fold.
    let paid_total: u32 = orders.iter().filter(|o| o.paid).map(|o| o.amount).sum();
    let biggest = orders.iter().max_by_key(|o| o.amount).map(|o| o.customer);
    let all_paid = orders.iter().all(|o| o.paid);
    println!("paid = {paid_total}, biggest = {biggest:?}, all paid = {all_paid}");

    // Group by key with fold into a sorted map.
    let by_customer = orders.iter().fold(BTreeMap::new(), |mut acc, o| {
        *acc.entry(o.customer).or_insert(0) += o.amount;
        acc
    });
    println!("{by_customer:?}");

    // enumerate, zip, rev, chain, windows, chunks.
    let labels: Vec<String> = orders
        .iter()
        .enumerate()
        .map(|(i, o)| format!("{}:{}", i + 1, o.customer))
        .collect();
    println!("{labels:?}");
    let pairs: Vec<(char, i32)> = "abc".chars().rev().zip([1, 2, 3]).collect();
    println!("{pairs:?}");
    let amounts: Vec<u32> = orders.iter().map(|o| o.amount).collect();
    let rising = amounts.windows(2).filter(|w| w[1] > w[0]).count();
    println!(
        "rising steps = {rising}, chunks = {:?}",
        amounts.chunks(3).collect::<Vec<_>>()
    );

    // collect can build a Result: the first Err stops the iteration.
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{good:?} | {}", bad.is_err());

    // partition splits one iterator into two collections.
    let (paid, unpaid): (Vec<&Order>, Vec<&Order>) = orders.iter().partition(|o| o.paid);
    println!(
        "{} paid, {} unpaid, first unpaid = {:?}",
        paid.len(),
        unpaid.len(),
        unpaid[0]
    );
}

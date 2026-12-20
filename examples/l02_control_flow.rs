//! Lecture 02: functions, expressions, if, loop, while, for, match.
//! Run with: cargo run --example l02_control_flow

/// Parameters always carry types. The return type follows `->`.
fn square(n: i64) -> i64 {
    n * n // no semicolon: this expression is the return value
}

/// `if` is an expression, so there is no ternary operator.
fn sign(n: i64) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

/// `match` must cover every case. The compiler checks it.
fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

fn classify(code: u16) -> &'static str {
    match code {
        200 => "ok",
        301 | 302 => "redirect",
        400..=499 => "client error",
        c if c >= 500 => "server error", // match guard
        _ => "other",
    }
}

/// The unit type `()` is what a function returns when it returns nothing.
fn log(msg: &str) {
    println!("[log] {msg}");
}

fn main() {
    println!("square(7) = {}, sign(-3) = {}", square(7), sign(-3));

    // `loop` runs forever until `break`, and `break` can carry a value.
    let mut attempts = 0;
    let found = loop {
        attempts += 1;
        if square(attempts) > 50 {
            break attempts;
        }
    };
    println!("first n with n*n > 50 is {found}");

    // `while` for condition-driven loops.
    let mut n = 27_u64;
    let mut steps = 0;
    while n != 1 {
        n = match n % 2 {
            0 => n / 2,
            _ => 3 * n + 1,
        };
        steps += 1;
    }
    println!("collatz(27) takes {steps} steps");

    // `for` iterates over anything iterable. Ranges are half-open; `..=` is inclusive.
    for i in 1..=15 {
        print!("{} ", fizzbuzz(i));
    }
    println!();

    // Labels let you break out of an outer loop.
    'outer: for a in 1..10 {
        for b in a..10 {
            if a * b == 42 {
                println!("{a} * {b} = 42");
                break 'outer;
            }
        }
    }

    for code in [200, 302, 404, 503, 100] {
        log(&format!("{code} -> {}", classify(code)));
    }
}

//! Lecture 01: variables, mutability, shadowing, scalar and compound types.
//! Run with: cargo run --example l01_basics

const MAX_RETRIES: u32 = 3; // constants need a type and are inlined at compile time

fn main() {
    // Bindings are immutable unless you ask for `mut`.
    let x = 5;
    let mut y = 10;
    y += x;
    println!("x = {x}, y = {y}");

    // Shadowing creates a new binding. The type may change.
    let input = "42";
    let input: i32 = input.parse().expect("not a number");
    println!("parsed = {input}");

    // Scalar types. Integer width is always explicit: i8..i128, u8..u128, isize, usize.
    let small: u8 = 250;
    let ratio: f64 = 0.75;
    let flag = true;
    let letter = 'ß'; // char is a 4-byte Unicode scalar value, not a UTF-16 unit
    println!("{small} {ratio} {flag} {letter}");

    // Overflow is never silent in debug builds. Pick the behaviour you want.
    println!("checked  = {:?}", small.checked_add(10)); // None
    println!("wrapping = {}", small.wrapping_add(10)); // 4
    println!("saturate = {}", small.saturating_add(10)); // 255

    // Casts with `as` truncate. Use TryFrom when the value might not fit.
    let big = 300_i32;
    println!("as u8    = {}", big as u8); // 44
    println!("try_from = {:?}", u8::try_from(big)); // Err(..)

    // Compound types: tuples and fixed-size arrays live on the stack.
    let point: (i32, f64) = (3, 4.5);
    let (px, py) = point; // destructuring
    let grid = [0u8; 4]; // four zeros
    let primes = [2, 3, 5, 7];
    println!("{px} {py} {} {:?} len={}", point.0, grid, primes.len());

    // Blocks are expressions. The last line without `;` is the value.
    let area = {
        let w = 3;
        let h = 4;
        w * h
    };
    println!("area = {area}, MAX_RETRIES = {MAX_RETRIES}");

    // {:?} is Debug formatting, {:#?} is pretty Debug, {:>8.2} is width and precision.
    println!("{:?} | {:>8.2} | {:08b}", primes, ratio, small);
}

//! Lecture 04: references, the borrowing rules, and slices.
//! Run with: cargo run --example l04_borrowing

/// `&String` would work, but `&str` accepts both String and string literals.
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// A mutable borrow lets the callee change the value without owning it.
fn append_suffix(text: &mut String, suffix: &str) {
    text.push_str(suffix);
}

/// Returns a slice that borrows from the input. No allocation.
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(i) => &text[..i],
        None => text,
    }
}

fn sum(values: &[i64]) -> i64 {
    values.iter().sum()
}

/// Mutable slice: in-place change of a borrowed region.
fn double_all(values: &mut [i64]) {
    for v in values.iter_mut() {
        *v *= 2; // `*` dereferences the &mut i64
    }
}

fn main() {
    let mut title = String::from("agent state");

    // Any number of shared borrows may coexist.
    let r1 = &title;
    let r2 = &title;
    println!("{r1} / {r2} / words = {}", word_count(&title));
    // r1 and r2 are not used after this point, so their borrows have ended.
    // This is "non-lexical lifetimes": a borrow lasts until its last use.

    // Exactly one mutable borrow, and no shared borrows alive at the same time.
    append_suffix(&mut title, " ledger");
    println!("{title}");

    // The rule the compiler enforces, shown as code that does NOT compile:
    //
    //   let r = &title;
    //   title.push('!');      // error[E0502]: cannot borrow `title` as mutable
    //   println!("{r}");      //               because it is also borrowed as immutable

    // Slices are borrowed views: a pointer plus a length.
    let word = first_word(&title);
    println!("first word = {word}");

    let mut data = vec![1, 2, 3, 4, 5];
    println!(
        "sum of all = {}, sum of middle = {}",
        sum(&data),
        sum(&data[1..4])
    );
    double_all(&mut data[..2]);
    println!("{data:?}");

    // Two disjoint mutable borrows of one Vec need a helper such as split_at_mut.
    let (left, right) = data.split_at_mut(2);
    left[0] += right[0];
    println!("{data:?}");

    // References can never dangle. This does not compile:
    //
    //   fn dangle() -> &String { let s = String::new(); &s }
    //
    // The fix is to return the owned String.
}

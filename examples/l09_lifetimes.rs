//! Lecture 09: lifetimes.
//! Run with: cargo run --example l09_lifetimes

/// The result borrows from `a` or `b`, so the compiler needs to know it lives
/// no longer than both. `'a` names that relationship; it changes nothing at runtime.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Only `text` flows into the result, so only it needs the shared lifetime.
fn after_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.strip_prefix(prefix)
}

/// Elision: with one reference parameter the compiler fills in the lifetime.
/// This is `fn trim_key<'a>(line: &'a str) -> &'a str`.
fn trim_key(line: &str) -> &str {
    line.split('=').next().unwrap_or("").trim()
}

/// A struct that holds a reference must declare a lifetime.
/// A `Cursor` cannot outlive the text it reads.
struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self { rest: text }
    }

    /// Returns slices of the ORIGINAL text (`'a`), not of the cursor borrow.
    /// So tokens stay valid after the cursor itself is gone.
    fn next_token(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (token, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(token)
    }
}

/// Zero-copy tokenising: every `&str` in the Vec points into `text`.
fn tokens(text: &str) -> Vec<&str> {
    let mut cursor = Cursor::new(text);
    let mut out = Vec::new();
    while let Some(tok) = cursor.next_token() {
        out.push(tok);
    }
    out // the cursor is dropped here; the tokens live on because they borrow `text`
}

/// `'static` means "may live for the whole program". String literals are 'static.
fn level_name(level: u8) -> &'static str {
    match level {
        0 => "debug",
        1 => "info",
        _ => "error",
    }
}

fn main() {
    let a = String::from("revision");
    let result;
    {
        let b = String::from("head");
        // Fine here: `result` is used while both `a` and `b` are alive.
        println!("longest inside = {}", longest(&a, &b));
        // Using the &'static literal instead lets the result escape this block.
        result = longest(&a, "x");
    }
    println!("longest outside = {result}");

    // This does NOT compile, because `b` would be dropped while `r` still points at it:
    //
    //   let r;
    //   { let b = String::from("head"); r = longest(&a, &b); }
    //   println!("{r}");   // error[E0597]: `b` does not live long enough

    println!("{:?}", after_prefix("ledger/head", "ledger/"));
    println!("{:?}", trim_key(" port = 8080"));

    let line = String::from("  set status   ready  ");
    let toks = tokens(&line);
    println!("{toks:?} {}", level_name(1));
}

//! Lecture 15: trait objects, associated types, operator overloading,
//! conversions, typestate and const generics.
//! Run with: cargo run --example l15_advanced_traits

use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::ops::{Add, Mul};
use std::str::FromStr;

// --- 1. Trait objects: one collection, many concrete types, dynamic dispatch ---
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> String {
        "circle".into()
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "square".into()
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// --- 2. Associated types: the implementor picks the types, not the caller ---
trait Codec {
    type Item;
    type Error: Display;
    fn decode(&self, raw: &str) -> Result<Self::Item, Self::Error>;
}

struct CsvInts;

impl Codec for CsvInts {
    type Item = Vec<i64>;
    type Error = std::num::ParseIntError;
    fn decode(&self, raw: &str) -> Result<Vec<i64>, Self::Error> {
        raw.split(',').map(|p| p.trim().parse()).collect()
    }
}

fn decode_or_report<C: Codec>(codec: &C, raw: &str) -> Option<C::Item> {
    codec
        .decode(raw)
        .map_err(|e| println!("  decode error: {e}"))
        .ok()
}

// --- 3. Operator overloading and the newtype pattern ---
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Paise(i64);

impl Add for Paise {
    type Output = Paise;
    fn add(self, rhs: Paise) -> Paise {
        Paise(self.0 + rhs.0)
    }
}

impl Mul<i64> for Paise {
    type Output = Paise;
    fn mul(self, qty: i64) -> Paise {
        Paise(self.0 * qty)
    }
}

impl Display for Paise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rs {}.{:02}", self.0 / 100, self.0 % 100)
    }
}

// --- 4. Conversions: From, TryFrom, FromStr ---
#[derive(Debug, PartialEq)]
struct IntentId(String);

impl TryFrom<&str> for IntentId {
    type Error = String;
    fn try_from(raw: &str) -> Result<Self, String> {
        let ok = !raw.is_empty()
            && raw.len() <= 96
            && raw
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if ok {
            Ok(IntentId(raw.to_string()))
        } else {
            Err(format!("invalid intent id: {raw:?}"))
        }
    }
}

impl FromStr for IntentId {
    type Err = String;
    fn from_str(raw: &str) -> Result<Self, String> {
        IntentId::try_from(raw)
    }
}

impl From<IntentId> for String {
    fn from(id: IntentId) -> String {
        id.0
    }
}

// --- 5. Typestate: illegal transitions do not compile ---
struct Disabled;
struct Enabled;

struct Approval<State> {
    draft_hash: String,
    _state: PhantomData<State>, // zero-sized marker; exists only in the type
}

impl Approval<Disabled> {
    fn template(draft_hash: &str) -> Self {
        Approval {
            draft_hash: draft_hash.to_string(),
            _state: PhantomData,
        }
    }
    /// Consumes the disabled approval, so the old value cannot be reused.
    fn enable(self) -> Approval<Enabled> {
        Approval {
            draft_hash: self.draft_hash,
            _state: PhantomData,
        }
    }
}

/// Only an enabled approval is accepted. There is no runtime check to forget.
fn post(approval: &Approval<Enabled>) -> String {
    format!("posted draft {}", approval.draft_hash)
}

// --- 6. Const generics: the array length is part of the type ---
#[derive(Debug, PartialEq)]
struct Digest<const N: usize>([u8; N]);

impl<const N: usize> Digest<N> {
    fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}

// --- 7. Blanket impl and extension trait ---
trait Describe {
    fn describe(&self) -> String;
}

/// Every type that implements Display gets `describe` for free.
impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("<{self}>")
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let names: Vec<String> = shapes.iter().map(|s| s.name()).collect();
    println!("{names:?} total area = {:.2}", total_area(&shapes));

    println!("{:?}", decode_or_report(&CsvInts, "1, 2, 3"));
    println!("{:?}", decode_or_report(&CsvInts, "1, two"));

    let total = Paise(1250) * 3 + Paise(99);
    println!("{total} | cheaper than Rs 50? {}", total < Paise(5000));

    let id: Result<IntentId, _> = "change-one".parse();
    println!("{id:?} | {:?}", IntentId::try_from("bad id!"));
    let raw: String = id.unwrap().into();
    println!("back to String: {raw}");

    let template = Approval::<Disabled>::template("ab12");
    // post(&template);            // error[E0308]: expected `Approval<Enabled>`
    let approved = template.enable();
    println!("{}", post(&approved));

    let short = Digest([0xde, 0xad, 0xbe, 0xef]);
    let long: Digest<8> = Digest([1; 8]);
    println!("{} {} ", short.hex(), long.hex());
    // short == long would not compile: Digest<4> and Digest<8> are different types.

    println!("{} {}", 42.describe(), total.describe());
}

//! Lecture 11: using the library crate from a binary.
//! Run with: cargo run --example l11_modules_testing
//! Test with: cargo test geometry

// An example is its own crate, so it reaches the library by package name
// and sees only `pub` items.
use rust_study::geometry::units::inches_to_cm;
use rust_study::geometry::{self, Rect};

/// Modules can also be declared inline. Items are private unless marked `pub`.
mod report {
    use super::Rect;

    pub fn line(name: &str, rect: &Rect) -> String {
        format!(
            "{name:<8} area={:>7.2} perimeter={:>6.2}",
            rect.area(),
            rect.perimeter()
        )
    }
}

fn main() {
    let a4 = Rect::new(21.0, 29.7).expect("positive sides");
    let photo = Rect::new(inches_to_cm(4.0), inches_to_cm(6.0)).expect("positive sides");
    println!("{}", report::line("A4", &a4));
    println!("{}", report::line("photo", &photo));

    // Fields are private, so this would not compile outside the module:
    //   let r = Rect { width: 1.0, height: 1.0 };   // error[E0451]: field is private
    println!("invalid -> {:?}", Rect::new(0.0, 5.0));
    println!("cm per inch = {}", geometry::units::CM_PER_INCH);
}

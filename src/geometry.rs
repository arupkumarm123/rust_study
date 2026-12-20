//! Lecture 11: modules, visibility, unit tests and doc tests.

/// A rectangle with private fields. Code outside this module must use `new`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    width: f64,
    height: f64,
}

impl Rect {
    /// Builds a rectangle, rejecting sides that are not positive and finite.
    ///
    /// The example below is a doc test: `cargo test` compiles and runs it.
    ///
    /// ```
    /// use rust_study::geometry::Rect;
    /// let r = Rect::new(3.0, 4.0).unwrap();
    /// assert_eq!(r.area(), 12.0);
    /// assert!(Rect::new(-1.0, 4.0).is_none());
    /// ```
    pub fn new(width: f64, height: f64) -> Option<Self> {
        if is_valid_side(width) && is_valid_side(height) {
            Some(Self { width, height })
        } else {
            None
        }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    pub fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    pub fn scale(&self, factor: f64) -> Option<Self> {
        Self::new(self.width * factor, self.height * factor)
    }
}

/// Private helper: not visible outside this module.
fn is_valid_side(side: f64) -> bool {
    side.is_finite() && side > 0.0
}

/// A nested module. `pub(crate)` items are visible in this crate only.
pub mod units {
    pub const CM_PER_INCH: f64 = 2.54;

    pub fn inches_to_cm(inches: f64) -> f64 {
        inches * CM_PER_INCH
    }

    /// Converts and rounds to two decimal places.
    pub fn inches_to_cm_rounded(inches: f64) -> f64 {
        round2(inches_to_cm(inches))
    }

    pub(crate) fn round2(value: f64) -> f64 {
        (value * 100.0).round() / 100.0
    }
}

/// Unit tests live next to the code and can reach private items.
/// `#[cfg(test)]` compiles this module only for `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_and_perimeter() {
        let r = Rect::new(2.0, 5.0).unwrap();
        assert_eq!(r.area(), 10.0);
        assert_eq!(r.perimeter(), 14.0);
    }

    #[test]
    fn rejects_bad_sides() {
        assert!(Rect::new(0.0, 1.0).is_none());
        assert!(Rect::new(1.0, f64::NAN).is_none());
        assert!(!is_valid_side(f64::INFINITY)); // private function, reachable here
    }

    #[test]
    fn scaling_keeps_shape() {
        let r = Rect::new(1.0, 2.0).unwrap().scale(3.0).unwrap();
        assert_eq!(r, Rect::new(3.0, 6.0).unwrap());
    }

    #[test]
    fn unit_conversion_rounds() {
        assert_eq!(units::round2(units::inches_to_cm(1.5)), 3.81);
        assert_eq!(units::inches_to_cm_rounded(1.5), 3.81);
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn unwrap_on_invalid_panics() {
        Rect::new(-1.0, 1.0).unwrap();
    }
}

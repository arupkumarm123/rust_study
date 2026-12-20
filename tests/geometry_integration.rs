//! Integration test for lecture 11. Files in `tests/` are separate crates,
//! so they see only the public API of `rust_study`.

use rust_study::geometry::{Rect, units};

#[test]
fn public_api_round_trip() {
    let r = Rect::new(2.0, 3.0).expect("valid sides");
    let doubled = r.scale(2.0).expect("valid factor");
    assert_eq!(doubled.area(), 4.0 * r.area());
    assert!((units::inches_to_cm(10.0) - 25.4).abs() < 1e-9);
}

#[test]
fn scale_by_zero_is_rejected() {
    let r = Rect::new(2.0, 3.0).unwrap();
    assert!(r.scale(0.0).is_none());
}

//! Lecture 16: declarative macros, unsafe Rust and FFI.
//! Run with: cargo run --example l16_macros_unsafe

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};

// --- Declarative macros: pattern matching on syntax, expanded at compile time ---

/// `map!{ "a" => 1, "b" => 2 }` builds a BTreeMap.
/// `$( ... ),*` repeats; `$(,)?` allows a trailing comma.
macro_rules! map {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($key, $value); )*
        m
    }};
}

/// Recursive macro with several arms: the maximum of any number of expressions.
macro_rules! max_of {
    ( $x:expr ) => { $x };
    ( $x:expr, $( $rest:expr ),+ ) => {{
        let a = $x;
        let b = max_of!( $( $rest ),+ );
        if a > b { a } else { b }
    }};
}

/// Macros can generate items. This one stamps out validated string newtypes.
macro_rules! string_id {
    ( $name:ident, max_len = $max:expr ) => {
        #[derive(Debug, Clone, PartialEq)]
        struct $name(String);

        impl $name {
            fn new(raw: &str) -> Option<Self> {
                if !raw.is_empty() && raw.len() <= $max {
                    Some(Self(raw.to_string()))
                } else {
                    None
                }
            }
        }
    };
}

string_id!(IntentId, max_len = 96);
string_id!(Namespace, max_len = 16);

// --- Unsafe Rust ---

/// A safe function with an unsafe body. The `assert!` upholds the invariant,
/// so callers cannot cause undefined behaviour. This is how std's split_at_mut works.
fn split_at_mut_demo(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    assert!(mid <= values.len());
    let len = values.len();
    let ptr = values.as_mut_ptr();
    // SAFETY: `mid <= len`, so both ranges lie inside the original slice and do not overlap.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// An unsafe function: the CALLER must uphold the contract in the `# Safety` section.
///
/// # Safety
/// `ptr` must point to at least `index + 1` initialised, readable `u32` values.
unsafe fn read_at(ptr: *const u32, index: usize) -> u32 {
    // SAFETY: guaranteed by this function's own safety contract.
    unsafe { *ptr.add(index) }
}

// --- FFI: calling C. Declarations are a promise the compiler cannot check. ---
unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn abs(x: i32) -> i32;
}

fn c_string_length(text: &str) -> Option<usize> {
    let c_text = CString::new(text).ok()?; // fails if `text` contains a NUL byte
    // SAFETY: `c_text` is a valid NUL-terminated string that lives across the call.
    Some(unsafe { strlen(c_text.as_ptr()) })
}

fn main() {
    let ports = map! { "http" => 80, "https" => 443, "ssh" => 22, };
    println!("{ports:?}");
    println!("max = {}", max_of!(3, 9, 4, 7));
    println!(
        "{:?} {:?}",
        IntentId::new("change-one"),
        Namespace::new("this-name-is-far-too-long")
    );

    // Macros you already use: println!, vec!, format!, assert!, matches!, dbg!.
    println!("{}", matches!(ports.get("ssh"), Some(22)));

    let mut data = [1, 2, 3, 4, 5];
    let (left, right) = split_at_mut_demo(&mut data, 2);
    left[0] = 10;
    right[0] = 30;
    println!("{data:?}");

    // Raw pointers can be created in safe code. Only dereferencing them is unsafe.
    let numbers = [7u32, 8, 9];
    let ptr = numbers.as_ptr();
    // SAFETY: `ptr` points to 3 initialised u32 values and index 2 is in range.
    let third = unsafe { read_at(ptr, 2) };
    println!("third = {third}");

    // SAFETY: `abs` has no preconditions for values other than i32::MIN.
    println!(
        "abs(-5) = {}, strlen = {:?}",
        unsafe { abs(-5) },
        c_string_length("ledger")
    );
    println!("interior NUL -> {:?}", c_string_length("a\0b"));
}

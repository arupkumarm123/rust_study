//! Lecture 03: ownership, moves, Copy, Clone and Drop.
//! Run with: cargo run --example l03_ownership

/// A type that announces when it is dropped, so we can watch destruction order.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop({})", self.0);
    }
}

/// Taking `String` by value moves ownership into the function.
fn consume(s: String) -> usize {
    s.len()
} // `s` is dropped here

/// Giving ownership back through the return value.
fn shout(mut s: String) -> String {
    s.push('!');
    s
}

fn main() {
    // 1. Move: heap-owning types transfer ownership on assignment.
    let a = String::from("ledger");
    let b = a; // `a` is moved; using `a` after this line is a compile error
    println!("b = {b}");

    // 2. Clone: an explicit deep copy.
    let c = b.clone();
    println!("b = {b}, c = {c}");

    // 3. Copy: simple stack-only types are copied bit for bit, so both stay usable.
    let n = 42;
    let m = n;
    println!("n = {n}, m = {m}");

    // 4. Passing by value moves as well.
    let len = consume(c);
    println!("consumed a string of length {len}");
    // println!("{c}"); // error[E0382]: borrow of moved value: `c`

    // 5. Ownership can be handed back.
    let louder = shout(b);
    println!("{louder}");

    // 6. Values drop in reverse order of declaration when their scope ends.
    println!("entering scope");
    {
        let _first = Noisy("first");
        let _second = Noisy("second");
        let moved = Noisy("moved out early");
        drop(moved); // explicit early drop: `drop` just takes ownership
        println!("  end of scope");
    }
    println!("left scope");

    // 7. A move out of a collection needs care: Vec owns its elements.
    let names = vec![String::from("alice"), String::from("bob")];
    let first = names[0].clone(); // `let first = names[0];` would not compile
    let all: Vec<String> = names.into_iter().collect(); // into_iter moves each element out
    println!("{first} {all:?}");
}

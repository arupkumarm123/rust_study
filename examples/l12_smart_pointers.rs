//! Lecture 12: Box, Rc, Weak, RefCell, Cow and Deref.
//! Run with: cargo run --example l12_smart_pointers

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::{Rc, Weak};

/// Box<T> puts a value on the heap. A recursive type needs it, because
/// otherwise the compiler cannot compute the size of `Expr`.
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(expr: &Expr) -> i64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

/// A tree where children are shared (Rc) and the parent link is Weak,
/// so parent and child do not keep each other alive forever.
struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn adopt(parent: &Rc<Node>, child: &Rc<Node>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Deref lets a wrapper be used like the value it wraps.
struct Meters(f64);

impl Deref for Meters {
    type Target = f64;
    fn deref(&self) -> &f64 {
        &self.0
    }
}

/// Cow: return the borrowed input when no change is needed, allocate only otherwise.
fn normalise(key: &str) -> Cow<'_, str> {
    if key.chars().any(|c| c.is_ascii_uppercase() || c == ' ') {
        Cow::Owned(key.trim().to_ascii_lowercase().replace(' ', "_"))
    } else {
        Cow::Borrowed(key)
    }
}

/// Interior mutability behind a shared reference: a call counter.
struct Meter {
    calls: Cell<u32>,
    log: RefCell<Vec<String>>,
}

impl Meter {
    fn record(&self, what: &str) {
        // `&self`, yet state changes. Cell copies values in and out; RefCell checks borrows at runtime.
        self.calls.set(self.calls.get() + 1);
        self.log.borrow_mut().push(what.to_string());
    }
}

fn main() {
    // (2 + 3) * 4
    let expr = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(2)), Box::new(Expr::Num(3)))),
        Box::new(Expr::Num(4)),
    );
    println!("eval = {}", eval(&expr));

    // Rc: several owners, reference counted, single thread only.
    let shared = Rc::new(String::from("shared config"));
    let a = Rc::clone(&shared); // bumps the count; no deep copy
    let b = Rc::clone(&shared);
    println!("{a} / {b} / owners = {}", Rc::strong_count(&shared));
    drop(a);
    println!("owners after drop = {}", Rc::strong_count(&shared));

    // Rc<RefCell<T>>: shared AND mutable.
    let ledger = Rc::new(RefCell::new(vec![1, 2]));
    let writer = Rc::clone(&ledger);
    writer.borrow_mut().push(3);
    println!("ledger = {:?}", ledger.borrow());
    // The borrow rules still apply, but at runtime:
    let reading = ledger.borrow();
    println!("second writer allowed? {}", ledger.try_borrow_mut().is_ok()); // false
    drop(reading);

    // Weak breaks reference cycles.
    let root = node("root");
    let leaf = node("leaf");
    adopt(&root, &leaf);
    let parent_name = leaf.parent.borrow().upgrade().map(|p| p.name.clone());
    println!(
        "leaf parent = {parent_name:?}, root children = {}, root strong = {}, weak = {}",
        root.children.borrow().len(),
        Rc::strong_count(&root),
        Rc::weak_count(&root)
    );
    drop(root);
    println!(
        "after dropping root, parent = {:?}",
        leaf.parent.borrow().upgrade().map(|p| p.name.clone())
    );

    let height = Meters(1.82);
    println!("deref: {} {}", *height + 0.1, height.sqrt()); // f64 methods through Deref

    for key in ["status", "Draft Hash "] {
        let out = normalise(key);
        let kind = if matches!(out, Cow::Borrowed(_)) {
            "borrowed"
        } else {
            "owned"
        };
        println!("{key:?} -> {out:?} ({kind})");
    }

    let meter = Meter {
        calls: Cell::new(0),
        log: RefCell::new(Vec::new()),
    };
    meter.record("read");
    meter.record("write");
    println!("{} calls: {:?}", meter.calls.get(), meter.log.borrow());
}

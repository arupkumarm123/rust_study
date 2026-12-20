//! Lecture 05: structs, methods, enums and pattern matching.
//! Run with: cargo run --example l05_structs_enums

#[derive(Debug, Clone, PartialEq)]
struct Account {
    id: u32,
    owner: String,
    balance_paise: i64,
}

impl Account {
    /// Associated function (no `self`): the usual constructor convention.
    fn new(id: u32, owner: &str) -> Self {
        Self {
            id,
            owner: owner.to_string(),
            balance_paise: 0,
        }
    }

    /// `&self` reads, `&mut self` changes, `self` consumes.
    fn balance_rupees(&self) -> f64 {
        self.balance_paise as f64 / 100.0
    }

    fn apply(&mut self, tx: &Transaction) {
        match tx {
            Transaction::Deposit(amount) => self.balance_paise += amount,
            Transaction::Withdraw(amount) => self.balance_paise -= amount,
            Transaction::Transfer { amount, .. } => self.balance_paise -= amount,
            Transaction::Close => self.balance_paise = 0,
        }
    }
}

/// Tuple struct used as a newtype: a distinct type with zero runtime cost.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paise(i64);

/// Each variant can carry different data. This is a sum type.
#[derive(Debug)]
enum Transaction {
    Deposit(i64),
    Withdraw(i64),
    Transfer { to: u32, amount: i64 },
    Close,
}

fn describe(tx: &Transaction) -> String {
    match tx {
        Transaction::Deposit(a) if *a >= 100_000 => format!("large deposit of {a}"),
        Transaction::Deposit(a) => format!("deposit of {a}"),
        Transaction::Withdraw(a) => format!("withdrawal of {a}"),
        Transaction::Transfer { to, amount } => format!("transfer of {amount} to #{to}"),
        Transaction::Close => "close".to_string(),
    }
}

fn parse_amount(text: &str) -> Option<Paise> {
    // `let else` handles the failure branch up front and keeps the happy path flat.
    let Ok(value) = text.trim().parse::<i64>() else {
        return None;
    };
    Some(Paise(value))
}

fn main() {
    let mut account = Account::new(7, "Arup");
    let txs = [
        Transaction::Deposit(250_000),
        Transaction::Withdraw(40_000),
        Transaction::Transfer {
            to: 9,
            amount: 10_000,
        },
    ];
    for tx in &txs {
        println!("{}", describe(tx));
        account.apply(tx);
    }
    println!("{account:?} -> Rs {:.2}", account.balance_rupees());

    // Struct update syntax copies the remaining fields from another value.
    let copy = Account {
        id: 8,
        ..account.clone()
    };
    println!("same owner: {}", copy.owner == account.owner);

    // `if let` matches one pattern and ignores the rest.
    if let Some(Paise(p)) = parse_amount(" 1250 ") {
        println!("parsed {p} paise");
    }
    println!("bad input -> {:?}", parse_amount("12x"));

    // `while let` loops for as long as the pattern matches.
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();

    // Destructuring works in `let` and in function parameters too.
    let Account { id, owner, .. } = &account;
    println!("#{id} belongs to {owner}");
    account.apply(&Transaction::Close);
    println!("closed: {}", account.balance_paise);
}

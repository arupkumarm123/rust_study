//! Lecture 06: Option, Result, custom error types and the `?` operator.
//! Run with: cargo run --example l06_errors

use std::collections::HashMap;
use std::fmt;
use std::num::ParseIntError;

/// One enum per module or crate that lists every way an operation can fail.
#[derive(Debug)]
enum ConfigError {
    MissingKey(&'static str),
    BadLine {
        line: usize,
        text: String,
    },
    BadNumber {
        key: &'static str,
        source: ParseIntError,
    },
    OutOfRange {
        key: &'static str,
        value: u64,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey(key) => write!(f, "missing key `{key}`"),
            Self::BadLine { line, text } => write!(f, "line {line} is not key=value: `{text}`"),
            Self::BadNumber { key, .. } => write!(f, "`{key}` is not a number"),
            Self::OutOfRange { key, value } => write!(f, "`{key}` = {value} is out of range"),
        }
    }
}

/// Implementing std::error::Error makes the type work with `Box<dyn Error>` and `source()`.
impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Config {
    port: u16,
    workers: u64,
    name: String,
}

fn parse_lines(text: &str) -> Result<HashMap<&str, &str>, ConfigError> {
    let mut map = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // ok_or_else turns Option into Result; `?` returns early on Err.
        let (key, value) = line.split_once('=').ok_or_else(|| ConfigError::BadLine {
            line: i + 1,
            text: line.to_string(),
        })?;
        map.insert(key.trim(), value.trim());
    }
    Ok(map)
}

fn number(map: &HashMap<&str, &str>, key: &'static str) -> Result<u64, ConfigError> {
    let raw = map.get(key).ok_or(ConfigError::MissingKey(key))?;
    raw.parse::<u64>()
        .map_err(|source| ConfigError::BadNumber { key, source })
}

fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let map = parse_lines(text)?;
    let port = number(&map, "port")?;
    let port = u16::try_from(port).map_err(|_| ConfigError::OutOfRange {
        key: "port",
        value: port,
    })?;
    let workers = number(&map, "workers")?;
    // Option combinators: map, unwrap_or, and friends replace null checks.
    let name = map
        .get("name")
        .map(|s| s.to_string())
        .unwrap_or_else(|| "unnamed".to_string());
    Ok(Config {
        port,
        workers,
        name,
    })
}

/// `main` may return a Result. `Box<dyn Error>` accepts any error type through `?`.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let good = "# service\nport = 8080\nworkers = 4\nname = ledger";
    let cfg = parse_config(good)?;
    println!("{cfg:?} -> {}:{} x{}", cfg.name, cfg.port, cfg.workers);

    let cases = [
        ("port = 8080", "missing workers"),
        ("port = eighty\nworkers = 1", "bad number"),
        ("port = 70000\nworkers = 1", "out of range"),
        ("port 8080", "bad line"),
    ];
    for (text, label) in cases {
        match parse_config(text) {
            Ok(cfg) => println!("{label}: unexpected success {cfg:?}"),
            Err(err) => {
                // Walk the cause chain through `source()`.
                let cause = std::error::Error::source(&err).map(|e| e.to_string());
                println!("{label}: {err} (cause: {cause:?})");
            }
        }
    }

    // Option basics.
    let maybe: Option<&str> = Some("42");
    let doubled = maybe.and_then(|s| s.parse::<i32>().ok()).map(|n| n * 2);
    let missing: Option<i32> = "x".parse().ok();
    println!("doubled = {doubled:?}, default = {}", missing.unwrap_or(0));
    Ok(())
}

//! Lecture 17: serde, serde_json, and a hand-written canonical JSON encoder.
//! Run with: cargo run --example l17_serde_canonical

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

// --- Part 1: serde derive ---

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct ToolCall {
    #[serde(rename = "tool")]
    name: String,
    args: BTreeMap<String, serde_json::Value>,
    #[serde(default)] // missing in the input -> 0
    retries: u32,
    #[serde(skip_serializing_if = "Option::is_none")] // None -> field left out
    note: Option<String>,
    status: Status,
}

/// `tag` puts the variant name in a field, which is how most JSON APIs model unions.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Status {
    Pending,
    Done { duration_ms: u64 },
    Failed { reason: String },
}

// --- Part 2: canonical encoding ---

/// A restricted JSON model: no floats, and maps are sorted because BTreeMap sorts.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}

#[derive(Debug, PartialEq)]
enum CanonError {
    Float,
    IntOutOfRange,
    Parse(String),
}

impl TryFrom<serde_json::Value> for Value {
    type Error = CanonError;

    fn try_from(v: serde_json::Value) -> Result<Self, CanonError> {
        use serde_json::Value as J;
        Ok(match v {
            J::Null => Value::Null,
            J::Bool(b) => Value::Bool(b),
            J::Number(n) if n.is_f64() => return Err(CanonError::Float),
            J::Number(n) => Value::Int(n.as_i64().ok_or(CanonError::IntOutOfRange)?),
            J::String(s) => Value::Str(s),
            J::Array(items) => Value::List(
                items
                    .into_iter()
                    .map(Value::try_from)
                    .collect::<Result<_, _>>()?,
            ),
            J::Object(map) => Value::Map(
                map.into_iter()
                    .map(|(k, v)| Ok((k, Value::try_from(v)?)))
                    .collect::<Result<_, CanonError>>()?,
            ),
        })
    }
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c), // everything else, including non-ASCII, is written as UTF-8
        }
    }
    out.push('"');
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Str(s) => write_string(out, s),
        Value::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Map(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, key);
                out.push(':');
                write_value(out, item);
            }
            out.push('}');
        }
    }
}

/// One value, one byte string: sorted keys, no spaces, trailing newline.
fn canonical(value: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_value(&mut out, value);
    out.push('\n');
    out.into_bytes()
}

/// Accepts only bytes that are already canonical: parse, re-encode, compare.
fn decode(bytes: &[u8]) -> Result<Value, CanonError> {
    let parsed: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| CanonError::Parse(e.to_string()))?;
    let value = Value::try_from(parsed)?;
    if canonical(&value) != bytes {
        return Err(CanonError::Parse("not canonical".to_string()));
    }
    Ok(value)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"{"tool":"search","args":{"q":"rust","limit":5},"status":{"kind":"done","duration_ms":42}}"#;
    let call: ToolCall = serde_json::from_str(input)?;
    println!("{call:?}");
    println!("{}", serde_json::to_string(&call)?);

    let failed = ToolCall {
        name: "fetch".into(),
        args: BTreeMap::new(),
        retries: 2,
        note: Some("gave up".into()),
        status: Status::Failed {
            reason: "timeout".into(),
        },
    };
    println!("{}", serde_json::to_string_pretty(&failed)?);

    // Wrong shapes are errors, not silent nulls.
    let bad =
        serde_json::from_str::<ToolCall>(r#"{"tool":"x","args":{},"status":{"kind":"nope"}}"#);
    println!("bad input rejected: {}", bad.is_err());

    // Two spellings of the same data give the same canonical bytes and the same hash.
    let a: serde_json::Value = serde_json::from_str(r#"{"b": [1, 2], "a": "ü", "c": null}"#)?;
    let b: serde_json::Value = serde_json::from_str(r#"{"c":null,"a":"\u00fc","b":[1,2]}"#)?;
    let (ca, cb) = (
        canonical(&Value::try_from(a).unwrap()),
        canonical(&Value::try_from(b).unwrap()),
    );
    print!("canonical: {}", String::from_utf8_lossy(&ca));
    println!("equal = {}, sha256 = {}…", ca == cb, &sha256_hex(&ca)[..16]);

    println!("round trip ok: {}", decode(&ca).is_ok());
    println!("spaces rejected: {:?}", decode(b"{\"a\": 1}\n"));
    println!("float rejected: {:?}", decode(b"{\"a\":1.5}\n"));
    let control = canonical(&Value::Str("tab\there\u{01}".into()));
    print!("escapes: {}", String::from_utf8_lossy(&control));
    Ok(())
}

# Lecture 17: Serialisation and canonical encoding

**Goal:** use `serde` for everyday JSON, and write a canonical encoder for when the exact bytes matter.

**Example:** `cargo run --example l17_serde_canonical` ([source](../examples/l17_serde_canonical.rs))

## serde in one picture

`serde` separates **what** your data is from **which format** it is written in. You derive two traits on your types; format crates such as `serde_json`, `toml`, `bincode` and `serde_yaml` do the rest. The code is generated at compile time, with no reflection.

```rust
#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct ToolCall {
    #[serde(rename = "tool")]
    name: String,
    args: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    retries: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    status: Status,
}

let call: ToolCall = serde_json::from_str(input)?;
let text = serde_json::to_string(&call)?;
```

| Attribute | Effect |
| --- | --- |
| `rename = "..."`, `rename_all = "snake_case"` | Field or variant names in the output |
| `default` | Missing field takes `Default::default()` |
| `skip_serializing_if = "..."` | Leave the field out when the predicate holds |
| `deny_unknown_fields` | Reject input with extra fields |
| `flatten` | Inline a nested struct's fields |

Compared with Jackson: the same idea, but a wrong shape is a typed `Err` at the boundary, and nothing is ever silently `null`.

## Enums as tagged unions

```rust
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Status {
    Pending,
    Done { duration_ms: u64 },
    Failed { reason: String },
}
// {"kind":"done","duration_ms":42}
```

This is how LLM tool calls, events and message types are modelled. Unknown variants are rejected at parse time.

`serde_json::Value` is the untyped tree for when the shape is not known in advance. Prefer typed structs wherever you can.

## Why canonical encoding

If you hash or sign JSON, two encodings of the same data must give the same bytes. Plain JSON does not guarantee that:

- Key order is free.
- Whitespace is free.
- `"ü"` and `"\u00fc"` are the same string.
- `1`, `1.0` and `1e0` may be the same number.

A canonical form picks exactly one encoding per value.

## The encoder in the example

Rules: keys sorted by code point, no whitespace, integers only, minimal escapes, one trailing newline.

```rust
enum Value { Null, Bool(bool), Int(i64), Str(String), List(Vec<Value>), Map(BTreeMap<String, Value>) }
```

Design choices worth noticing:

1. **A restricted model.** There is no `Float` variant, so a float cannot be encoded. The type system enforces the rule.
2. **`BTreeMap` for maps.** Sorted iteration is a property of the data structure, not a step someone must remember.
3. **Hand-written output.** The encoder does not depend on how `serde_json` happens to print, so a library upgrade or a Cargo feature cannot change your hashes.
4. **Decode by round trip.** `decode` parses, re-encodes and compares bytes. Anything that is not already canonical is rejected, including duplicates and extra spaces.

```rust
fn decode(bytes: &[u8]) -> Result<Value, CanonError> {
    let value = Value::try_from(serde_json::from_slice::<serde_json::Value>(bytes)?)?;
    if canonical(&value) != bytes { return Err(CanonError::Parse("not canonical".into())); }
    Ok(value)
}
```

## Traps when two languages must agree

| Trap | What goes wrong |
| --- | --- |
| Integer range | Python integers are unbounded; `i64` is not |
| Nesting depth | Parsers have different recursion limits |
| Escapes | Hex digit case, and which control characters get short forms |
| Key order | Code point order and UTF-16 order differ for some characters |
| Cargo features | `serde_json/preserve_order` changes map ordering for the whole build |

Golden test vectors shared by both implementations are the only reliable defence.

## Exercises

1. Add `#[serde(deny_unknown_fields)]` to `ToolCall` and feed it an extra field.
2. Add a `Status::Retrying { attempt: u32 }` variant and round-trip it.
3. Extend `Value::try_from` to reject integers outside ±(2^53 − 1), the range all JSON tools agree on.
4. Add a maximum nesting depth of 64 to `write_value` and return an error beyond it.
5. Write a test with ten hand-checked golden vectors: input value, expected bytes, expected SHA-256.

## Check yourself

- Why does the example not call `serde_json::to_string` to produce canonical bytes?
- How does the round-trip check reject duplicate keys?

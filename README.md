# json-partial

A zero-dependency Rust library that parses **incomplete or truncated JSON** strings on a best-effort basis.

Useful when consuming streamed JSON (e.g. from an LLM that emits tokens one by one) and you want a usable value at every intermediate step.

## Features

- **Zero dependencies** — only the Rust standard library.
- **Best-effort completion** — unclosed strings, objects, and arrays are automatically closed; partial literals (`t` → `true`) are completed; truncated numbers are parsed as-is.
- **Full JSON support** — handles nested structures, escape sequences (including `\uXXXX`), negative numbers, exponents, and multibyte UTF-8.
- **Simple API** — one function: `parse_json`.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
json_partial = "0.1.0"
```

## Quick Start

```rust
use json_partial::parse_json;

fn main() {
    let value = parse_json(r#"{"name": "Alice", "items": [1, 2"#);
    println!("{}", value);
    // => {"items": [1, 2], "name": "Alice"}
}
```

## How It Works

The parser reads the input byte-by-byte. When it hits the end of input unexpectedly, it applies the following rules:

| Truncation point                       | Completion strategy                |
|----------------------------------------|------------------------------------|
| Empty / whitespace only                | `null`                             |
| `{` or `{"` (empty key, no content)    | `{}`                               |
| `{"key` (key without closing quote)    | `{"key": null}`                    |
| `{"key":` (colon but no value)         | `{"key": null}`                    |
| `{"key": "val` (unclosed string value) | `{"key": "val"}`                   |
| `[1, 2,` (trailing comma)              | `[1, 2]`                           |
| `t` / `tr` / `tru`                     | `true`                             |
| `f` / `fa` / ...                       | `false`                            |
| `n` / `nu` / `nul`                     | `null`                             |
| `1.` (dot without decimals)            | `1.0`                              |
| Nested structures                      | Each level is closed automatically |

## Output Type

```rust
pub enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Value>),
    Object(Map<String, Value>),
}

pub enum Number {
    Int(i64),
    Float(f64),
}

/// BTreeMap<String, Value> — keys are sorted alphabetically.
pub type Map<K, V> = std::collections::BTreeMap<K, V>;
```

`Value` implements `Display`, so you can call `.to_string()` to get valid JSON output.

## Examples

```rust
use json_partial::parse_json;

assert_eq!(parse_json("").to_string(), "null");
assert_eq!(parse_json("{").to_string(), "{}");
assert_eq!(parse_json(r#"{"a"#).to_string(), r#"{"a": null}"#);
assert_eq!(parse_json(r#"{"a": "apple"#).to_string(), r#"{"a": "apple"}"#);
assert_eq!(parse_json(r#"{"c": t"#).to_string(), r#"{"c": true}"#);
assert_eq!(parse_json(r#"{"d": 1."#).to_string(), r#"{"d": 1.0}"#);
assert_eq!(parse_json(r#"[1, 2, {"a": "apple"#).to_string(), r#"[1, 2, {"a": "apple"}]"#);
```

## License

MIT

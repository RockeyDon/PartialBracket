//! # Partial JSON Parser
//!
//! A best-effort JSON parser that can handle incomplete/truncated JSON strings.
//! When the input is cut off at any point, the parser attempts to produce the
//! most reasonable complete JSON value.
//!
//! ## Quick Start
//!
//! ```rust
//! use json_partial::parse_json;
//!
//! let value = parse_json(r#"{"name": "Alice", "items": [1, 2"#);
//! println!("{}", value);
//! // => {"items": [1, 2], "name": "Alice"}
//! ```

mod parser;
mod utils;
mod value;

pub use parser::parse_json;
pub use value::{Map, Number, Value};

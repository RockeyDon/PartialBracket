use crate::value::{Map, Number, Value};

/// Parse a (possibly incomplete) JSON string and return the best-effort [`Value`].
///
/// If the input is empty (or only whitespace), returns [`Value::Null`].
///
/// # Examples
///
/// ```
/// use json_partial::parse_json;
///
/// // Complete JSON works as expected
/// let v = parse_json(r#"{"key": "value"}"#);
/// assert_eq!(v.to_string(), r#"{"key":"value"}"#);
///
/// // Truncated JSON is completed with sensible defaults
/// let v = parse_json(r#"{"key": "val"#);
/// assert_eq!(v.to_string(), r#"{"key":"val"}"#);
/// ```
pub fn parse_json(input: &str) -> Value {
    let mut parser = Parser::new(input);
    parser.parse_value()
}

// ---------------------------------------------------------------------------
// Internal parser
// ---------------------------------------------------------------------------

struct Parser<'a> {
    chars: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            chars: input.as_bytes(),
            pos: 0,
        }
    }

    // -- helpers ------------------------------------------------------------

    #[inline]
    fn is_eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    #[inline]
    fn peek(&self) -> Option<u8> {
        if self.is_eof() {
            None
        } else {
            Some(self.chars[self.pos])
        }
    }

    #[inline]
    fn advance(&mut self) -> Option<u8> {
        if self.is_eof() {
            None
        } else {
            let b = self.chars[self.pos];
            self.pos += 1;
            Some(b)
        }
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\n' | b'\r' => {
                    self.pos += 1;
                }
                _ => break,
            }
        }
    }

    // -- value --------------------------------------------------------------

    pub(crate) fn parse_value(&mut self) -> Value {
        self.skip_ws();
        match self.peek() {
            None => Value::Null,
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => Value::String(self.parse_string().into()),
            Some(b't') => self.parse_true(),
            Some(b'f') => self.parse_false(),
            Some(b'n') => self.parse_null(),
            Some(b) if b == b'-' || b.is_ascii_digit() => self.parse_number(),
            Some(_) => Value::Null,
        }
    }

    // -- object -------------------------------------------------------------

    fn parse_object(&mut self) -> Value {
        self.advance(); // consume '{'
        let mut map = Map::new();

        loop {
            self.skip_ws();
            match self.peek() {
                None => return Value::Object(map),
                Some(b'}') => {
                    self.advance();
                    return Value::Object(map);
                }
                Some(b',') => {
                    self.advance();
                    self.skip_ws();
                    if self.is_eof() {
                        return Value::Object(map);
                    }
                    if self.peek() == Some(b'}') {
                        self.advance();
                        return Value::Object(map);
                    }
                }
                _ => {}
            }

            // Expect a key string
            self.skip_ws();
            if self.is_eof() || self.peek() != Some(b'"') {
                return Value::Object(map);
            }

            let (key, key_truncated) = self.parse_string_ext();

            // A truncated empty key (e.g. `{"`) means the member is
            // completely absent — discard it.
            if key_truncated && key.is_empty() {
                return Value::Object(map);
            }

            self.skip_ws();
            if self.is_eof() {
                map.insert(key.into(), Value::Null);
                return Value::Object(map);
            }

            if self.peek() == Some(b':') {
                self.advance();
            } else {
                map.insert(key.into(), Value::Null);
                return Value::Object(map);
            }

            self.skip_ws();
            if self.is_eof() {
                map.insert(key.into(), Value::Null);
                return Value::Object(map);
            }

            let val = self.parse_value();
            map.insert(key.into(), val);
        }
    }

    // -- array --------------------------------------------------------------

    fn parse_array(&mut self) -> Value {
        self.advance(); // consume '['
        let mut arr: Vec<Value> = Vec::new();

        loop {
            self.skip_ws();
            match self.peek() {
                None => return Value::Array(arr.into()),
                Some(b']') => {
                    self.advance();
                    return Value::Array(arr.into());
                }
                Some(b',') => {
                    self.advance();
                    self.skip_ws();
                    if self.is_eof() {
                        return Value::Array(arr.into());
                    }
                    if self.peek() == Some(b']') {
                        self.advance();
                        return Value::Array(arr.into());
                    }
                }
                _ => {}
            }

            let val = self.parse_value();
            arr.push(val);
        }
    }

    // -- string -------------------------------------------------------------

    /// Parse a JSON string, returning `(content, was_truncated)`.
    fn parse_string_ext(&mut self) -> (String, bool) {
        self.advance(); // consume opening '"'
        let mut s = String::new();

        loop {
            match self.advance() {
                None => return (s, true),
                Some(b'"') => return (s, false),
                Some(b'\\') => match self.advance() {
                    None => return (s, true),
                    Some(b'"') => s.push('"'),
                    Some(b'\\') => s.push('\\'),
                    Some(b'/') => s.push('/'),
                    Some(b'b') => s.push('\u{0008}'),
                    Some(b'f') => s.push('\u{000C}'),
                    Some(b'n') => s.push('\n'),
                    Some(b'r') => s.push('\r'),
                    Some(b't') => s.push('\t'),
                    Some(b'u') => {
                        let mut hex = String::with_capacity(4);
                        for _ in 0..4 {
                            match self.advance() {
                                Some(c) if (c as char).is_ascii_hexdigit() => {
                                    hex.push(c as char);
                                }
                                _ => break,
                            }
                        }
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(ch) = char::from_u32(code) {
                                s.push(ch);
                            }
                        }
                    }
                    Some(other) => s.push(other as char),
                },
                Some(b) => {
                    if b < 0x80 {
                        s.push(b as char);
                    } else {
                        let (needed, mut codepoint) = if b & 0xE0 == 0xC0 {
                            (1, (b & 0x1F) as u32)
                        } else if b & 0xF0 == 0xE0 {
                            (2, (b & 0x0F) as u32)
                        } else if b & 0xF8 == 0xF0 {
                            (3, (b & 0x07) as u32)
                        } else {
                            continue;
                        };
                        let mut ok = true;
                        for _ in 0..needed {
                            match self.advance() {
                                Some(cont) if cont & 0xC0 == 0x80 => {
                                    codepoint = (codepoint << 6) | (cont & 0x3F) as u32;
                                }
                                _ => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            if let Some(ch) = char::from_u32(codepoint) {
                                s.push(ch);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Convenience wrapper that discards the truncation flag.
    fn parse_string(&mut self) -> String {
        self.parse_string_ext().0
    }

    // -- literals -----------------------------------------------------------

    fn parse_true(&mut self) -> Value {
        self.consume_literal("true");
        Value::Bool(true)
    }

    fn parse_false(&mut self) -> Value {
        self.consume_literal("false");
        Value::Bool(false)
    }

    fn parse_null(&mut self) -> Value {
        self.consume_literal("null");
        Value::Null
    }

    fn consume_literal(&mut self, literal: &str) {
        for expected in literal.bytes() {
            match self.peek() {
                Some(b) if b == expected => {
                    self.advance();
                }
                _ => return,
            }
        }
    }

    // -- number -------------------------------------------------------------

    fn parse_number(&mut self) -> Value {
        let start = self.pos;
        let mut has_dot = false;
        let mut has_exp = false;

        if self.peek() == Some(b'-') {
            self.advance();
        }

        self.consume_digits();

        if self.peek() == Some(b'.') {
            has_dot = true;
            self.advance();
            self.consume_digits();
        }

        if let Some(b'e' | b'E') = self.peek() {
            has_exp = true;
            self.advance();
            if let Some(b'+' | b'-') = self.peek() {
                self.advance();
            }
            self.consume_digits();
        }

        let raw = std::str::from_utf8(&self.chars[start..self.pos]).unwrap_or("0");

        if has_dot {
            let n: f64 = raw.parse().unwrap_or(0.0);
            match Number::from_f64(n) {
                Some(n) => Value::Number(n),
                None => unreachable!(),
            }
        } else if has_exp {
            let n: f64 = raw.parse().unwrap_or(0.0);
            if n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
                Value::Number((n as i64).into())
            } else {
                match Number::from_f64(n) {
                    Some(n) => Value::Number(n),
                    None => unreachable!(),
                }
            }
        } else if let Ok(n) = raw.parse::<i64>() {
            Value::Number(n.into())
        } else if let Ok(n) = raw.parse::<f64>() {
            match Number::from_f64(n) {
                Some(n) => Value::Number(n),
                None => Value::Null
            }
        } else {
            Value::Number(0i64.into())
        }
    }

    fn consume_digits(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.advance();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(input: &str) -> String {
        parse_json(input).to_string()
    }

    #[test]
    fn unit_parse_string() {
        let mut parser = Parser::new("\"hello\"");
        let (s, trunc) = parser.parse_string_ext();
        assert_eq!(s, "hello");
        assert!(!trunc);
    }

    #[test]
    fn unit_parse_string_truncated() {
        let mut parser = Parser::new("\"hel");
        let (s, trunc) = parser.parse_string_ext();
        assert_eq!(s, "hel");
        assert!(trunc);
    }

    #[test]
    fn unit_parse_number_int() {
        assert_eq!(p("42"), "42");
    }

    #[test]
    fn unit_parse_number_negative() {
        assert_eq!(p("-7"), "-7");
    }

    #[test]
    fn unit_parse_number_float() {
        assert_eq!(p("3.14"), "3.14");
    }

    #[test]
    fn unit_parse_number_exp_int() {
        assert_eq!(p("1e10"), "10000000000");
    }

    #[test]
    fn unit_parse_number_dot_only() {
        assert_eq!(p("1."), "1.0");
    }

    #[test]
    fn unit_parse_invalid_number() {
        assert_eq!(p("Na"), "null");
    }
}

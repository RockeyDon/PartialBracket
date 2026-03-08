use json_partial::{Number, Value, parse_json};

// Helper: parse and return the Display string.
fn p(input: &str) -> String {
    parse_json(input).to_string()
}

// ==========================================================================
// All examples from aims.md
// ==========================================================================

#[test]
fn empty_input() {
    assert_eq!(parse_json(""), Value::Null);
    assert_eq!(p(""), "null");
}

#[test]
fn open_brace() {
    assert_eq!(p("{"), "{}");
}

#[test]
fn open_brace_quote() {
    assert_eq!(p("{\""), "{}");
}

#[test]
fn partial_key() {
    assert_eq!(p("{\"a"), r#"{"a":null}"#);
}

#[test]
fn key_colon() {
    assert_eq!(p("{\"a\":"), r#"{"a":null}"#);
}

#[test]
fn key_colon_open_string() {
    assert_eq!(p("{\"a\": \""), r#"{"a":""}"#);
}

#[test]
fn key_colon_partial_string_one() {
    assert_eq!(p("{\"a\": \"a"), r#"{"a":"a"}"#);
}

#[test]
fn key_colon_partial_string_word() {
    assert_eq!(p("{\"a\": \"apple"), r#"{"a":"apple"}"#);
}

#[test]
fn key_colon_string_no_close_brace() {
    assert_eq!(p("{\"a\": \"apple\""), r#"{"a":"apple"}"#);
}

#[test]
fn complete_object() {
    assert_eq!(p("{\"a\": \"apple\"}"), r#"{"a":"apple"}"#);
}

#[test]
fn open_array_in_object() {
    assert_eq!(p("{\"b\": ["), r#"{"b":[]}"#);
}

#[test]
fn partial_true() {
    assert_eq!(p("{\"c\": t"), r#"{"c":true}"#);
}

#[test]
fn partial_false() {
    assert_eq!(p("{\"c\": f"), r#"{"c":false}"#);
}

#[test]
fn partial_null_in_object() {
    assert_eq!(p("{\"c\": n"), r#"{"c":null}"#);
}

#[test]
fn integer_in_object() {
    assert_eq!(p("{\"d\": 1"), r#"{"d":1}"#);
}

#[test]
fn float_dot_only() {
    assert_eq!(p("{\"d\": 1."), r#"{"d":1.0}"#);
}

#[test]
fn float_value() {
    assert_eq!(p("{\"d\": 1.2"), r#"{"d":1.2}"#);
}

#[test]
fn open_bracket() {
    assert_eq!(p("["), "[]");
}

#[test]
fn bare_open_quote() {
    assert_eq!(p("\""), r#""""#);
}

#[test]
fn bare_true() {
    assert_eq!(p("t"), "true");
}

#[test]
fn bare_false() {
    assert_eq!(p("f"), "false");
}

#[test]
fn bare_null() {
    assert_eq!(p("n"), "null");
}

#[test]
fn nested_partial() {
    assert_eq!(p("[1, 2, {\"a\": \"apple"), r#"[1,2,{"a":"apple"}]"#);
}

// ==========================================================================
// Additional edge cases
// ==========================================================================

#[test]
fn whitespace_only() {
    assert_eq!(parse_json("   "), Value::Null);
}

#[test]
fn complete_array() {
    assert_eq!(p("[1, 2, 3]"), "[1,2,3]");
}

#[test]
fn nested_objects() {
    assert_eq!(p("{\"a\": {\"b\": 1}}"), r#"{"a":{"b":1}}"#);
}

#[test]
fn partial_nested_object() {
    assert_eq!(p("{\"a\": {\"b"), r#"{"a":{"b":null}}"#);
}

#[test]
fn negative_number() {
    assert_eq!(p("-42"), "-42");
}

#[test]
fn exponent_number() {
    assert_eq!(p("1e10"), "10000000000");
}

#[test]
fn string_with_escapes() {
    assert_eq!(p(r#""hello\nworld""#), r#""hello\nworld""#);
}

#[test]
fn truncated_after_comma_in_array() {
    assert_eq!(p("[1, 2,"), "[1,2]");
}

#[test]
fn truncated_after_comma_in_object() {
    assert_eq!(p("{\"a\": 1,"), r#"{"a":1}"#);
}

#[test]
fn multiple_keys() {
    assert_eq!(p("{\"a\": 1, \"b\": 2}"), r#"{"a":1,"b":2}"#);
}

#[test]
fn bool_true_complete() {
    assert_eq!(p("true"), "true");
}

#[test]
fn bool_false_complete() {
    assert_eq!(p("false"), "false");
}

#[test]
fn null_complete() {
    assert_eq!(p("null"), "null");
}

#[test]
fn empty_object_key() {
    assert_eq!(p("{\"\":1}"), r#"{"":1}"#);
}

#[test]
fn deeply_nested_truncation() {
    assert_eq!(
        p("{\"a\":[{\"b\":[1,2,{\"c\":\"d"),
        r#"{"a":[{"b":[1,2,{"c":"d"}]}]}"#
    );
}

// ==========================================================================
// Value variant checks
// ==========================================================================

#[test]
fn value_variant_null() {
    assert_eq!(parse_json("null"), Value::Null);
}

#[test]
fn value_variant_bool() {
    assert_eq!(parse_json("true"), Value::Bool(true));
    assert_eq!(parse_json("false"), Value::Bool(false));
}

#[test]
fn value_variant_number_int() {
    assert_eq!(parse_json("42"), Value::Number(42i64.into()));
}

#[test]
fn value_variant_number_float() {
    assert_eq!(
        parse_json("3.14"),
        match Number::from_f64(3.14f64) {
            Some(n) => Value::Number(n),
            None => Value::Null,
        }
    );
}

#[test]
fn value_variant_string() {
    assert_eq!(
        parse_json("\"hello\""),
        Value::String("hello".to_string().into())
    );
}

#[test]
fn value_variant_array() {
    assert_eq!(
        parse_json("[1, 2]"),
        Value::Array(vec![Value::Number(1i64.into()), Value::Number(2i64.into()),].into())
    );
}

#[test]
fn value_variant_object() {
    let val = parse_json("{\"x\": 10}");
    match val {
        Value::Object(ref map) => {
            assert_eq!(map.get("x"), Some(&Value::Number(10i64.into())));
        }
        _ => panic!("expected Object"),
    }
}

// ==========================================================================
// Unicode & escape sequences
// ==========================================================================

#[test]
fn unicode_escape() {
    assert_eq!(
        parse_json(r#""\u0041""#),
        Value::String("A".to_string().into())
    );
}

#[test]
fn truncated_unicode_escape() {
    // \u00 is incomplete — parser keeps what it can
    let val = parse_json(r#""\u00"#);
    assert!(matches!(val, Value::String(_)));
}

#[test]
fn multibyte_utf8_string() {
    // \u0301 is the combining acute accent — the result is "cafe" + U+0301
    assert_eq!(
        parse_json("\"cafe\\u0301\""),
        Value::String("cafe\u{0301}".to_string().into()),
    );
}

// ==========================================================================
// Whitespace tolerance
// ==========================================================================

#[test]
fn leading_trailing_whitespace() {
    assert_eq!(p("  42  "), "42");
}

#[test]
fn whitespace_inside_object() {
    assert_eq!(p("  {  \"a\"  :  1  }  "), r#"{"a":1}"#);
}

#[test]
fn whitespace_inside_array() {
    assert_eq!(p("  [ 1 , 2 , 3 ]  "), "[1,2,3]");
}

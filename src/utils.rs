/// Escape a string for JSON output.
// pub(crate) fn escape_json_string(s: &str) -> String {
//     let mut out = String::with_capacity(s.len());
//     for ch in s.chars() {
//         match ch {
//             '"' => out.push_str("\\\""),
//             '\\' => out.push_str("\\\\"),
//             '\u{0008}' => out.push_str("\\b"),
//             '\u{000C}' => out.push_str("\\f"),
//             '\n' => out.push_str("\\n"),
//             '\r' => out.push_str("\\r"),
//             '\t' => out.push_str("\\t"),
//             c if (c as u32) < 0x20 => {
//                 out.push_str(&format!("\\u{:04x}", c as u32));
//             }
//             c => out.push(c),
//         }
//     }
//     out
// }

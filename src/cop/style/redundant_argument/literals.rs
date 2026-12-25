//! Argument literal decoding and comparison for RedundantArgument.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::style::redundant_argument::config::ConfiguredArg;
use crate::parse::source::SourceFile;

pub(super) enum Value {
    Str(String),
    Int(i64),
    Bool(bool),
    Other,
}

/// Ruby's `String#inspect` for the value (control chars escaped).
pub(super) fn ruby_inspect_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        push_inspect_char(&mut out, c);
    }
    out.push('"');
    out
}

fn push_inspect_char(out: &mut String, c: char) {
    match c {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\n' => out.push_str("\\n"),
        '\t' => out.push_str("\\t"),
        '\r' => out.push_str("\\r"),
        '\0' => out.push_str("\\0"),
        c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02X}", c as u32)),
        c => out.push(c),
    }
}

fn escaped_char(next: char) -> Option<char> {
    match next {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        '0' => Some('\0'),
        'a' => Some('\u{7}'),
        'b' => Some('\u{8}'),
        'e' => Some('\u{1b}'),
        'f' => Some('\u{c}'),
        'v' => Some('\u{b}'),
        's' => Some(' '),
        '\n' => None,
        other => Some(other),
    }
}

fn decode_string_body(body: &str) -> String {
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(next) = chars.next() else {
            out.push('\\');
            break;
        };
        if let Some(decoded) = escaped_char(next) {
            out.push(decoded);
        }
    }
    out
}

/// Plain-literal content bytes; `None` with interpolation or exotic children.
fn plain_string_body(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "string_content" => body.extend_from_slice(node_bytes(source, child)),
            "escape_sequence" => body.extend_from_slice(node_bytes(source, child)),
            _ => return None,
        }
    }
    Some(body)
}

/// String content bytes of a plain literal (single/double quoted, %Q/%{}, etc).
fn string_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let raw = String::from_utf8(plain_string_body(source, node)?).ok()?;
    let quoted = node_bytes(source, node).first()?;
    if quoted == &b'\'' {
        // single quotes: only \' and \\ are escapes
        Some(
            raw.replace("\\\\", "\u{0}")
                .replace("\\'", "'")
                .replace('\u{0}', "\\"),
        )
    } else {
        Some(decode_string_body(&raw))
    }
}

fn symbol_value(source: &SourceFile, node: Node<'_>) -> Option<Value> {
    let text = node_text(source, node);
    Some(Value::Str(text[1..].to_string()))
}

fn int_value(source: &SourceFile, node: Node<'_>) -> Option<Value> {
    std::str::from_utf8(node_bytes(source, node))
        .ok()?
        .parse()
        .ok()
        .map(Value::Int)
}

fn literal_value(source: &SourceFile, node: Node<'_>) -> Option<Value> {
    match node.kind() {
        "string" => string_value(source, node).map(Value::Str),
        "simple_symbol" => symbol_value(source, node),
        "integer" => int_value(source, node),
        "float" => None, // not compared numerically; fall back to source
        "true" => Some(Value::Bool(true)),
        "false" => Some(Value::Bool(false)),
        "nil" => Some(Value::Other),
        _ => None,
    }
}

fn has_control_char(s: &str) -> bool {
    s.chars().any(|c| (c as u32) < 0x20 || c as u32 == 0x7f)
}

fn matches_configured(value: Value, configured: &ConfiguredArg) -> bool {
    match (value, configured.value()) {
        (Value::Str(v), Value::Str(s)) => v == s,
        (Value::Int(v), Value::Int(i)) => v == i,
        (Value::Bool(b), Value::Bool(b2)) => b == b2,
        _ => false,
    }
}

pub(super) fn argument_matches(
    source: &SourceFile,
    arg: Node<'_>,
    configured: &ConfiguredArg,
) -> bool {
    let inspect_text = configured.inspect();
    match literal_value(source, arg) {
        Some(Value::Str(v)) if has_control_char(&v) => ruby_inspect_str(&v) == inspect_text,
        Some(value) => matches_configured(value, configured),
        // dynamic argument: raw source against the inspect form
        None => node_text(source, arg) == inspect_text,
    }
}

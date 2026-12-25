//! Ruby string-literal unescaping for StringConcatenation.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

use super::parts::plain_string;

/// Plain string literal (no interpolation, not a heredoc).
pub(super) fn single_quoted(source: &SourceFile, node: Node<'_>) -> bool {
    node_bytes(source, node).first() == Some(&b'\'')
}

pub(super) fn literal_body(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let mut body = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if matches!(child.kind(), "string_content" | "escape_sequence") {
            body.extend_from_slice(node_bytes(source, child));
        }
    }
    Some(String::from_utf8_lossy(&body).into_owned())
}

/// Single-quoted: only `\\` and `\'` are escapes.
fn unescape_single(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('\'') => out.push('\''),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub(super) fn string_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if !plain_string(source, node) {
        return None;
    }
    let raw = literal_body(source, node)?;
    if single_quoted(source, node) {
        Some(unescape_single(&raw))
    } else {
        Some(unescape_double(&raw))
    }
}

fn control_char(next: char) -> Option<char> {
    match next {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        'a' => Some('\x07'),
        'b' => Some('\x08'),
        'e' => Some('\x1b'),
        'f' => Some('\x0c'),
        'v' => Some('\x0b'),
        's' => Some(' '),
        '0' => Some('\0'),
        _ => None,
    }
}

/// Interpret double-quoted Ruby literal escapes (subset covering literals
/// that may appear in concatenated strings).
fn unescape_double(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(next) = chars.next() else {
            out.push('\\');
            break;
        };
        if let Some(ctrl) = control_char(next) {
            out.push(ctrl);
        } else {
            match next {
                '\\' => out.push('\\'),
                '\'' | '"' | '#' => out.push(next),
                '\n' => {}
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
        }
    }
    out
}

fn double_escape(ch: char) -> Option<&'static str> {
    match ch {
        '\\' => Some("\\\\"),
        '"' => Some("\\\""),
        '\n' => Some("\\n"),
        '\t' => Some("\\t"),
        '\r' => Some("\\r"),
        '\x07' => Some("\\a"),
        '\x08' => Some("\\b"),
        '\x0b' => Some("\\v"),
        '\x0c' => Some("\\f"),
        '\x1b' => Some("\\e"),
        _ => None,
    }
}

/// Re-escape a value for a double-quoted literal (mirrors `inspect` minus quotes).
pub(super) fn escape_double(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(esc) = double_escape(ch) {
            out.push_str(esc);
        } else if ch == '#' {
            if chars.peek() == Some(&'{') {
                out.push_str("\\#");
            } else {
                out.push('#');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

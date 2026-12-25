//! Part collection and replacement bodies for StringConcatenation.

use tree_sitter::Node;

use crate::cop::shared::{for_each_descendant, node_bytes};
use crate::parse::source::SourceFile;

use super::unescape::{escape_double, single_quoted, string_value};

pub(super) fn plain_string(_source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .all(|c| matches!(c.kind(), "string_content" | "escape_sequence" | "\"" | "'"))
}

pub(super) fn multiline(source: &SourceFile, node: Node<'_>) -> bool {
    let (first, _) = source.offset_to_line_col(node.start_byte());
    let (last, _) = source.offset_to_line_col(node.end_byte().saturating_sub(1));
    first != last
}

fn has_block_descendant(node: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(node, |n| {
        if matches!(n.kind(), "block" | "do_block") {
            found = true;
        }
    });
    found
}

fn is_heredoc(source: &SourceFile, node: Node<'_>) -> bool {
    node_bytes(source, node).starts_with(b"<<")
}

/// `+`-chain top node.
pub(super) fn topmost_plus<'a>(source: &'a SourceFile, node: Node<'a>) -> Node<'a> {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if super::is_binary_plus(source, parent) {
            current = parent;
        } else {
            break;
        }
    }
    current
}

pub(super) fn collect_parts<'a>(source: &'a SourceFile, node: Node<'a>, parts: &mut Vec<Node<'a>>) {
    if super::is_binary_plus(source, node) {
        if let Some(left) = node.child_by_field_name("left") {
            collect_parts(source, left, parts);
        }
        if let Some(right) = node.child_by_field_name("right") {
            collect_parts(source, right, parts);
        }
    } else {
        parts.push(node);
    }
}

pub(super) fn uncorrectable(source: &SourceFile, part: Node<'_>) -> bool {
    multiline(source, part) || has_block_descendant(part) || is_heredoc(source, part)
}

pub(super) fn node_text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// Interpolated string: literal parts inline, other children by source.
fn interpolated_body(source: &SourceFile, part: Node<'_>) -> String {
    let mut out = String::new();
    let mut cur = part.walk();
    for child in part.children(&mut cur) {
        if child.kind() == "string_content" {
            out.push_str(&String::from_utf8_lossy(node_bytes(source, child)));
        } else if child.kind() == "interpolation" {
            let mut inner = child.walk();
            for expr in child.children(&mut inner) {
                if expr.is_named() {
                    out.push_str(&String::from_utf8_lossy(node_bytes(source, expr)));
                }
            }
        }
    }
    out
}

fn quoted_body(source: &SourceFile, part: Node<'_>, value: &str) -> String {
    if single_quoted(source, part) {
        // Escape backslashes and double quotes only.
        let mut out = String::with_capacity(value.len());
        for ch in value.chars() {
            if ch == '\\' || ch == '"' {
                out.push('\\');
            }
            out.push(ch);
        }
        return out;
    }
    escape_double(value)
}

/// Reference replacement body for one part.
pub(super) fn part_source(source: &SourceFile, part: Node<'_>) -> String {
    if part.kind() != "string" {
        return format!("#{{{}}}", node_text(source, part));
    }
    if let Some(value) = string_value(source, part) {
        return quoted_body(source, part, &value);
    }
    interpolated_body(source, part)
}

pub(super) fn replacement(source: &SourceFile, parts: &[Node<'_>]) -> String {
    let mut interpolated: Vec<String> = parts
        .iter()
        .map(|part| part_source(source, *part))
        .collect();
    for piece in &mut interpolated {
        if piece == "\"" {
            *piece = "\\\"".into();
        }
    }
    format!("\"{}\"", interpolated.concat())
}

/// `node.source =~ /\+\s*\n/` — a `+` followed by only spaces up to the newline.
pub(super) fn plus_before_newline(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'\n' {
                return true;
            }
        }
        i += 1;
    }
    false
}

//! Except-key selection and source rendering for HashExcept-style cops.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

pub(crate) struct BodyMatch<'a> {
    pub lhs: Node<'a>,
    pub rhs: Node<'a>,
    pub method: &'a [u8],
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// The side of the comparison that is the hash key.
fn except_key_of<'a>(
    source: &'a SourceFile,
    lhs: Node<'a>,
    rhs: Node<'a>,
    key: &[u8],
) -> Node<'a> {
    let (lhs, rhs) = (lhs, rhs);
    let lhs_bytes = &source.as_bytes()[lhs.start_byte()..lhs.end_byte()];
    if lhs_bytes == key {
        rhs
    } else {
        lhs
    }
}

fn named_kids_of(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

fn is_literal_key(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "simple_symbol" | "symbol" | "hash_key_symbol" | "string" | "integer" | "float"
    )
}

/// Reference `decorate_source` for percent-literal array elements.
fn decorate(source: &SourceFile, value: Node<'_>) -> String {
    let src = text(source, value);
    match value.kind() {
        "simple_symbol" | "symbol" | "bare_symbol" => format!(":{src}"),
        _ => format!("'{src}'"),
    }
}

/// Reference `except_key_source` — literal key(s) or `*var`.
fn key_source(source: &SourceFile, key: Node<'_>) -> String {
    if matches!(key.kind(), "array" | "symbol_array" | "string_array") {
        return array_key_source(source, key);
    }
    if is_literal_key(key) {
        text(source, key)
    } else {
        format!("*{}", text(source, key))
    }
}

fn array_key_source(source: &SourceFile, key: Node<'_>) -> String {
    let decorate_items = key.kind() != "array";
    let items: Vec<String> = named_kids_of(key)
        .iter()
        .map(|v| if decorate_items { decorate(source, *v) } else { text(source, *v) })
        .collect();
    items.join(", ")
}

/// Reference `safe_to_register_offense?` — `==`/`!=` need literal keys.
fn safe_key(method: &[u8], key: Node<'_>) -> bool {
    if method == b"==" || method == b"!=" {
        return matches!(key.kind(), "simple_symbol" | "symbol" | "string");
    }
    true
}

/// Key source for the offense, when the picked key is a safe literal.
pub(crate) fn except_key_source(
    source: &SourceFile,
    body: &BodyMatch<'_>,
    key: &[u8],
) -> Option<String> {
    let except_key = except_key_of(source, body.lhs, body.rhs, key);
    safe_key(body.method, except_key).then(|| key_source(source, except_key))
}

//! Node-kind helpers for Rails/ThreeStateBooleanColumn.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub(super) fn is_def_kind(kind: &str) -> bool {
    matches!(kind, "method" | "singleton_method")
}

pub(super) fn symbol_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let kind = node.kind();
    if kind != "hash_key_symbol" && kind != "simple_symbol" && kind != "symbol" {
        return None;
    }
    let bytes = node_bytes(source, node);
    Some(bytes.strip_prefix(b":").unwrap_or(bytes))
}

pub(super) fn string_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_bytes(source, c))
}

/// `(sym :boolean)` or `(str "boolean")`.
pub(super) fn is_boolean_type(source: &SourceFile, node: Node<'_>) -> bool {
    symbol_name(source, node) == Some(b"boolean")
        || string_value(source, node) == Some(b"boolean")
}

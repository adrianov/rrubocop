//! AST helpers for Rails/WhereRange.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

/// Content bytes of a plain string literal.
pub(super) fn string_content<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_bytes(source, c))
}

pub(super) fn node_source(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

/// The `pair` children of a hash node or an argument list.
pub(super) fn pair_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

/// All named children (used for array template values).
pub(super) fn pair_children_all(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

/// Pairs of a hash-literal argument or a trailing-kwargs run.
pub(super) fn hash_pair_nodes<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let holder = match node.kind() {
        "hash" => node,
        "pair" => node.parent()?,
        _ => return None,
    };
    Some(pair_children(holder))
}

/// Does this pair's key match `name` (raw symbol/string bytes)?
pub(super) fn key_matches(source: &SourceFile, pair: Node<'_>, name: &[u8]) -> bool {
    let Some(key) = pair.child_by_field_name("key") else {
        return false;
    };
    let bytes = node_bytes(source, key);
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" | "symbol" => {
            bytes.strip_prefix(b":").unwrap_or(bytes) == name
        }
        "string" => string_content(source, key) == Some(name),
        _ => false,
    }
}

/// Value node of the pair whose key matches `name`.
pub(super) fn named_pair_value<'s, 'a>(
    source: &'s SourceFile,
    pairs: &[Node<'a>],
    name: &[u8],
) -> Option<Node<'a>> {
    let pair = *pairs.iter().find(|p| key_matches(source, **p, name))?;
    pair.child_by_field_name("value")
}

/// Reference `parentheses_not_needed?`.
pub(super) fn parentheses_not_needed(node: Node<'_>) -> bool {
    match node.kind() {
        "identifier"
        | "instance_variable"
        | "class_variable"
        | "global_variable"
        | "string"
        | "string_with_interpolation"
        | "integer"
        | "float"
        | "simple_symbol"
        | "symbol"
        | "true"
        | "false"
        | "nil"
        | "array"
        | "hash"
        | "range"
        | "constant"
        | "scope_resolution"
        | "parenthesized_expression" => true,
        "call" | "command" | "command_call" => {
            crate::cop::shared::argument_nodes(node).is_empty() || node.kind() == "call"
        }
        _ => false,
    }
}

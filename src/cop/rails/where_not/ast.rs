//! AST helpers shared by the template-based `where` cops.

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

/// Pairs of a hash-literal argument or a trailing-kwargs run.
pub(super) fn hash_pair_nodes<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let holder = match node.kind() {
        "hash" => node,
        "pair" => node.parent()?,
        _ => return None,
    };
    Some(pair_children(holder))
}

/// The `pair` children of a hash node or an argument list.
pub(super) fn pair_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

/// Does this pair's key match `name` (`:name` symbol or `"name"` string)?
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

/// Value source of the pair whose key matches `name`.
pub(super) fn named_pair_value(source: &SourceFile, pairs: &[Node<'_>], name: &[u8]) -> Option<String> {
    let pair = *pairs.iter().find(|p| key_matches(source, **p, name))?;
    let value = pair.child_by_field_name("value")?;
    Some(node_source(source, value))
}

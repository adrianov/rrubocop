//! Hash-option helpers for Rails/InverseOf.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

fn pair_key<'a>(source: &'a SourceFile, pair: Node<'_>) -> Option<&'a [u8]> {
    let key = pair.child_by_field_name("key")?;
    let b = node_bytes(source, key);
    Some(match key.kind() {
        "hash_key_symbol" => b,
        "simple_symbol" | "symbol" => b.strip_prefix(b":").unwrap_or(b),
        _ => b,
    })
}

pub(super) fn pair_named(source: &SourceFile, pair: Node<'_>, name: &[u8]) -> bool {
    pair.kind() == "pair"
        && pair_key(source, pair) == Some(name)
        && pair.child_by_field_name("value").is_some()
}

pub(super) fn pair_nil_inverse(source: &SourceFile, pair: Node<'_>) -> bool {
    pair_named(source, pair, b"inverse_of")
        && pair
            .child_by_field_name("value")
            .is_some_and(|v| v.kind() == "nil")
}

pub(super) fn pair_set_inverse(source: &SourceFile, pair: Node<'_>) -> bool {
    pair_named(source, pair, b"inverse_of")
        && pair
            .child_by_field_name("value")
            .is_some_and(|v| v.kind() != "nil")
}

pub(super) fn push_pairs<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    match node.kind() {
        "pair" => out.push(node),
        "hash" => {
            let mut cur = node.walk();
            for child in node.named_children(&mut cur) {
                if child.kind() == "pair" {
                    out.push(child);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn any_opt(source: &SourceFile, opts: &[Node<'_>], name: &[u8]) -> bool {
    opts.iter().any(|p| pair_named(source, *p, name))
}

pub(super) fn node_has_splat(node: Node<'_>) -> bool {
    if node.kind() == "hash_splat_argument" {
        return true;
    }
    if node.kind() != "hash" {
        return false;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| c.kind() == "hash_splat_argument")
}

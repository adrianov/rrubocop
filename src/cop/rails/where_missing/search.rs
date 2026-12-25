//! Subtree search for the matching `where(<assoc>: { id: nil })` call.

use tree_sitter::Node;


use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::parse::source::SourceFile;

pub(crate) fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

pub(crate) fn method_is(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    is_call_kind(node.kind()) && call_method_name(source, node) == Some(name)
}

/// Symbol argument value (`:author` → `author`).
pub(crate) fn symbol_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let kind = node.kind();
    if kind != "simple_symbol" && kind != "symbol" {
        return None;
    }
    let bytes = node_bytes(source, node);
    Some(bytes.strip_prefix(b":").unwrap_or(bytes))
}

/// `where.key` bytes (`:authors` → `authors`).
pub(crate) fn key_pair_name<'a>(source: &'a SourceFile, key_pair: Node<'a>) -> &'a [u8] {
    let bytes = node_bytes(source, key_pair);
    bytes.strip_prefix(b":").unwrap_or(bytes)
}

/// `where.value.to_s.match?(/^#{lj.value}s?$/)` — plural or singular.
pub(crate) fn relationship_matches(
    source: &SourceFile,
    key_pair: Node<'_>,
    association: &[u8],
) -> bool {
    let where_key = key_pair_name(source, key_pair);
    let mut plural = association.to_vec();
    plural.push(b's');
    where_key == association || where_key == plural.as_slice()
}

/// Walk call receivers upward, stopping at `or`/`and` (reference
/// `root_receiver`).
fn root_receiver<'a>(source: &'a SourceFile, node: Node<'a>) -> Node<'a> {
    let Some(parent) = node.parent() else {
        return node;
    };
    let stops = !is_call_kind(parent.kind())
        || method_is(source, parent, b"or")
        || method_is(source, parent, b"and");
    if stops {
        node
    } else {
        root_receiver(source, parent)
    }
}

fn hash_pair_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

/// Pairs of a hash-literal argument or a trailing-kwargs run.
pub(crate) fn condition_pairs<'a>(
    _source: &SourceFile,
    where_node: Node<'a>,
    hash_arg: Node<'a>,
) -> Vec<Node<'a>> {
    match hash_arg.kind() {
        "hash" => hash_pair_children(hash_arg),
        "pair" => argument_nodes(where_node)
            .iter()
            .filter(|a| a.kind() == "pair")
            .map(|a| *a)
            .collect(),
        _ => Vec::new(),
    }
}

/// `(pair (sym k) (hash (pair (sym :id) (nil))))` shape.
pub(crate) fn missing_relationship_pair(source: &SourceFile, pair: Node<'_>) -> bool {
    let Some(value) = pair.child_by_field_name("value") else {
        return false;
    };
    if value.kind() != "hash" {
        return false;
    }
    hash_pair_children(value).iter().any(|inner| {
        inner.kind() == "pair"
            && inner.child_by_field_name("key").is_some_and(|k| {
                let bytes = node_bytes(source, k);
                bytes.strip_prefix(b":").unwrap_or(bytes) == b"id"
            })
            && inner.child_by_field_name("value").is_some_and(|v| v.kind() == "nil")
    })
}

fn is_missing_where_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if !method_is(source, node, b"where") {
        return None;
    }
    let first = *argument_nodes(node).first()?;
    if !matches!(first.kind(), "hash" | "pair") {
        return None;
    }
    let pairs = condition_pairs(source, node, first);
    let all_missing = pairs.iter().all(|p| missing_relationship_pair(source, *p));
    all_missing.then_some((node, pairs[0]))
}

fn for_each_node<'a>(node: Node<'a>, f: &mut dyn FnMut(Node<'a>)) {
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        for_each_node(child, f);
    }
}

/// First `(where <id: nil hash>)` call inside the same receiver chain,
/// with its key pair.
pub(crate) fn in_receiver_chain<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    let root = root_receiver(source, node);
    let mut found: Option<(Node<'a>, Node<'a>)> = None;
    for_each_node(root, &mut |candidate| {
        if found.is_none() {
            found = is_missing_where_call(source, candidate);
        }
    });
    let (where_node, key_pair) = found?;
    (root_receiver(source, where_node).id() == root.id()).then_some((where_node, key_pair))
}

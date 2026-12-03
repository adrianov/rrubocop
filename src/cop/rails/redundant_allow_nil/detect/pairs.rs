//! Hash pair helpers for RedundantAllowNil.

use tree_sitter::Node;

use crate::cop::shared::{named_kids, node_bytes};
use crate::parse::source::SourceFile;

fn symbol_key<'a>(source: &'a SourceFile, key: Node<'_>) -> Option<&'a [u8]> {
    let t = node_bytes(source, key);
    Some(t.strip_prefix(b":").unwrap_or(t))
}

fn string_key<'a>(source: &'a SourceFile, key: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = key.walk();
    key.named_children(&mut cur)
        .find(|n| n.kind() == "string_content")
        .map(|c| node_bytes(source, c))
}

pub(super) fn pair_key<'a>(source: &'a SourceFile, pair: Node<'_>) -> Option<&'a [u8]> {
    if pair.kind() != "pair" {
        return None;
    }
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => symbol_key(source, key),
        "string" => string_key(source, key),
        _ => None,
    }
}

pub(super) fn pair_val(pair: Node<'_>) -> Option<Node<'_>> {
    pair.child_by_field_name("value")
        .or_else(|| pair.named_child(1))
}

pub(super) fn find_pairs<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    match node.kind() {
        "pair" => out.push(node),
        "hash" | "argument_list" => {
            for kid in named_kids(node) {
                out.extend(find_pairs(kid));
            }
        }
        _ => {
            let mut cur = node.walk();
            for kid in node.named_children(&mut cur) {
                out.extend(find_pairs(kid));
            }
        }
    }
    out
}

fn sibling_range(pair: Node<'_>, siblings: &[Node<'_>]) -> Option<(usize, usize)> {
    let i = siblings.iter().position(|p| p.id() == pair.id())?;
    if let Some(next) = siblings.get(i + 1) {
        return Some((pair.start_byte(), next.start_byte()));
    }
    if i > 0 {
        return Some((siblings[i - 1].end_byte(), pair.end_byte()));
    }
    None
}

pub(super) fn remove_pair_range(
    source: &SourceFile,
    pair: Node<'_>,
    siblings: &[Node<'_>],
) -> (usize, usize) {
    if let Some(range) = sibling_range(pair, siblings) {
        return range;
    }
    let bytes = source.as_bytes();
    let mut s = pair.start_byte();
    while s > 0 && (bytes[s - 1] == b' ' || bytes[s - 1] == b',') {
        s -= 1;
    }
    (s, pair.end_byte())
}

//! Option pair helpers for skip_* filter cops.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn pair_key<'a>(source: &'a SourceFile, pair: Node<'_>) -> Option<&'a str> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => {
            Some(std::str::from_utf8(node_bytes(source, key)).ok()?.trim_start_matches(':'))
        }
        _ => None,
    }
}

pub(super) fn options_pairs<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    for arg in argument_nodes(node) {
        if arg.kind() == "hash" {
            out.extend(named_kids(arg).into_iter().filter(|p| p.kind() == "pair"));
        } else if arg.kind() == "pair" {
            out.push(arg);
        }
    }
    out
}

fn sibling_range(pair: Node<'_>, pairs: &[Node<'_>]) -> Option<(usize, usize)> {
    let i = pairs.iter().position(|p| p.id() == pair.id())?;
    if let Some(next) = pairs.get(i + 1) {
        return Some((pair.start_byte(), next.start_byte()));
    }
    if i > 0 {
        return Some((pairs[i - 1].end_byte(), pair.end_byte()));
    }
    None
}

pub(super) fn remove_pair(source: &SourceFile, pair: Node<'_>, pairs: &[Node<'_>]) -> (usize, usize) {
    if let Some(range) = sibling_range(pair, pairs) {
        return range;
    }
    let bytes = source.as_bytes();
    let mut s = pair.start_byte();
    while s > 0 && (bytes[s - 1] == b' ' || bytes[s - 1] == b',' || bytes[s - 1] == b'\n') {
        s -= 1;
    }
    (s, pair.end_byte())
}

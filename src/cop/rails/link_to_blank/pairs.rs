//! Hash-pair helpers for link_to target/rel.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_text};
use crate::parse::source::SourceFile;

pub(super) fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => {
            Some(node_text(source, key).trim_start_matches(':').to_string())
        }
        "string" => {
            let mut cur = key.walk();
            key.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

pub(super) fn pair_val_text(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let val = pair.child_by_field_name("value").or_else(|| pair.named_child(1))?;
    match val.kind() {
        "simple_symbol" => Some(node_text(source, val).trim_start_matches(':').to_string()),
        "string" => {
            let mut cur = val.walk();
            val.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

pub(super) fn blank_target(source: &SourceFile, pair: Node<'_>) -> bool {
    pair_key(source, pair).as_deref() == Some("target")
        && matches!(pair_val_text(source, pair).as_deref(), Some("_blank"))
}

pub(super) fn has_noopener(source: &SourceFile, pair: Node<'_>) -> bool {
    if pair_key(source, pair).as_deref() != Some("rel") {
        return false;
    }
    pair_val_text(source, pair).is_some_and(|v| {
        v.split_whitespace()
            .any(|p| p == "noopener" || p == "noreferrer")
    })
}

pub(super) fn collect_pairs<'a>(node: Node<'a>) -> Vec<Node<'a>> {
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

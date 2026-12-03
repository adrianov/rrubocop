//! Association option helpers.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_text};
use crate::parse::source::SourceFile;

pub(super) fn assoc_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let first = argument_nodes(node).into_iter().next()?;
    match first.kind() {
        "simple_symbol" => Some(node_text(source, first).trim_start_matches(':').to_string()),
        "string" => {
            let mut cur = first.walk();
            first
                .named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

pub(super) fn pairs_of<'a>(node: Node<'a>) -> Vec<Node<'a>> {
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

pub(super) fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    Some(node_text(source, key).trim_start_matches(':').to_string())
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

fn parent_class_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "class" {
            return Some(node_text(source, n.child_by_field_name("name")?));
        }
        p = n.parent();
    }
    None
}

fn underscore(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub(super) fn default_fk(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    assoc: &str,
    pairs: &[Node<'_>],
) -> Option<String> {
    if method == b"belongs_to" {
        return Some(format!("{assoc}_id"));
    }
    if let Some(as_pair) = pairs
        .iter()
        .copied()
        .find(|p| pair_key(source, *p).as_deref() == Some("as"))
    {
        if let Some(v) = pair_val_text(source, as_pair) {
            return Some(format!("{v}_id"));
        }
    }
    Some(format!("{}_id", underscore(&parent_class_name(source, node)?)))
}

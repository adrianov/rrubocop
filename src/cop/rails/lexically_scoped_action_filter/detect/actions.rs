//! Collect only/except action names and defined methods.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_text};
use crate::parse::source::SourceFile;

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    Some(node_text(source, key).trim_start_matches(':').to_string())
}

fn symbol_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(node_text(source, node).trim_start_matches(':').to_string()),
        "string" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

fn action_names(source: &SourceFile, val: Node<'_>) -> Vec<String> {
    match val.kind() {
        "array" => named_kids(val)
            .into_iter()
            .filter_map(|n| symbol_name(source, n))
            .collect(),
        _ => symbol_name(source, val).into_iter().collect(),
    }
}

fn pairs_from_arg(arg: Node<'_>) -> Vec<Node<'_>> {
    if arg.kind() == "hash" {
        named_kids(arg)
    } else if arg.kind() == "pair" {
        vec![arg]
    } else {
        Vec::new()
    }
}

fn only_except_names(source: &SourceFile, pair: Node<'_>) -> Vec<String> {
    if pair.kind() != "pair" {
        return Vec::new();
    }
    let key = pair_key(source, pair);
    if !matches!(key.as_deref(), Some("only" | "except")) {
        return Vec::new();
    }
    pair.child_by_field_name("value")
        .or_else(|| pair.named_child(1))
        .map(|val| action_names(source, val))
        .unwrap_or_default()
}

pub(super) fn collect_actions(source: &SourceFile, node: Node<'_>) -> Vec<String> {
    argument_nodes(node)
        .into_iter()
        .flat_map(pairs_from_arg)
        .flat_map(|pair| only_except_names(source, pair))
        .collect()
}

pub(super) fn defined_methods(source: &SourceFile, class_node: Node<'_>) -> Vec<String> {
    let mut out = Vec::new();
    crate::cop::shared::for_each_descendant(class_node, |n| {
        if n.kind() == "method" {
            if let Some(name) = n.child_by_field_name("name") {
                out.push(node_text(source, name));
            }
        }
    });
    out
}

pub(super) fn enclosing_class<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut p = node.parent();
    while let Some(n) = p {
        if matches!(n.kind(), "class" | "module") {
            return Some(n);
        }
        p = n.parent();
    }
    None
}

//! Locate HTTP status value nodes in controller/test helpers.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_text,
};
use crate::parse::source::SourceFile;

fn status_key(source: &SourceFile, pair: Node<'_>) -> bool {
    pair.child_by_field_name("key")
        .or_else(|| pair.named_child(0))
        .is_some_and(|key| node_text(source, key).trim_start_matches(':') == "status")
}

fn pair_value(pair: Node<'_>) -> Option<Node<'_>> {
    pair.child_by_field_name("value")
        .or_else(|| pair.named_child(1))
}

fn pairs_of(hashish: Node<'_>) -> Vec<Node<'_>> {
    if hashish.kind() == "hash" {
        named_kids(hashish)
            .into_iter()
            .filter(|p| p.kind() == "pair")
            .collect()
    } else if hashish.kind() == "pair" {
        vec![hashish]
    } else {
        Vec::new()
    }
}

fn pair_status_value<'a>(source: &SourceFile, hashish: Node<'a>) -> Option<Node<'a>> {
    pairs_of(hashish)
        .into_iter()
        .find(|pair| status_key(source, *pair))
        .and_then(pair_value)
}

fn status_from_args<'a>(source: &'a SourceFile, args: &[Node<'a>]) -> Vec<Node<'a>> {
    for arg in args {
        if let Some(v) = pair_status_value(source, *arg) {
            return vec![v];
        }
    }
    Vec::new()
}

pub(super) fn status_nodes<'a>(source: &'a SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    let Some(method) = call_method_name(source, node) else {
        return Vec::new();
    };
    if call_receiver(node).is_some() {
        return Vec::new();
    }
    let args = argument_nodes(node);
    match method {
        b"head" | b"assert_response" => args.first().copied().into_iter().collect(),
        b"render" | b"redirect_to" | b"assert_redirected_to" => status_from_args(source, &args),
        _ => Vec::new(),
    }
}

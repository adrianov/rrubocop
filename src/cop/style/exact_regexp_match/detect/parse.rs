use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

const METHODS: &[&[u8]] = &[b"=~", b"===", b"!~", b"match", b"match?"];

pub(super) fn regex_interpolation(regex: Node<'_>) -> bool {
    let mut cur = regex.walk();
    regex
        .named_children(&mut cur)
        .any(|c| c.kind() == "interpolation")
}

pub(super) fn from_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    let method = call_method_name(source, node)?;
    if !METHODS.contains(&method) {
        return None;
    }
    Some((
        call_receiver(node)?,
        method,
        argument_nodes(node).first().copied()?,
    ))
}

pub(super) fn from_binary<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    let op = binary_op(source, node)?;
    if op != b"=~" && op != b"===" && op != b"!~" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if right.kind() == "regex" {
        Some((left, op, right))
    } else if left.kind() == "regex" {
        Some((right, op, left))
    } else {
        None
    }
}

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

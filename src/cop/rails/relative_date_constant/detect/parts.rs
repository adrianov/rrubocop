//! Relative-date constant assignment detection.

use tree_sitter::Node;

use crate::cop::shared::call_method_name;
use crate::parse::source::SourceFile;

use super::super::super::util::Hit;

const RELATIVE: &[&[u8]] = &[
    b"since", b"from_now", b"after", b"ago", b"until", b"before", b"yesterday",
    b"tomorrow",
];

fn relative_method<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if !matches!(node.kind(), "call" | "command") {
        return None;
    }
    let method = call_method_name(source, node)?;
    RELATIVE.contains(&method).then_some(method)
}

fn nested_relative<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if matches!(node.kind(), "block" | "do_block") {
        return None;
    }
    if let Some(m) = relative_method(source, node) {
        return Some(m);
    }
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if let Some(m) = nested_relative(source, child) {
            return Some(m);
        }
    }
    None
}

pub(super) fn const_assign_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, &'a [u8])> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if !matches!(left.kind(), "constant" | "scope_resolution") {
        return None;
    }
    let method = nested_relative(source, right)?;
    Some((left, right, method))
}

pub(super) fn op_assign_hit(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    if !matches!(left.kind(), "constant" | "scope_resolution") {
        return None;
    }
    let method = relative_method(source, right)?;
    let name = std::str::from_utf8(method).unwrap_or("ago");
    Some(Hit::node(
        node,
        format!("Do not assign `{name}` to constants as it will be evaluated only once."),
    ))
}

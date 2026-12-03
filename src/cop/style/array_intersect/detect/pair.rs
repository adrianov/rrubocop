use tree_sitter::Node;

use super::{bin_op, unwrap};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::parse::source::SourceFile;

pub(super) fn pair<'a>(source: &'a SourceFile, recv: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let inner = unwrap(recv);
    amp_pair(source, inner)
        .or_else(|| intersection_pair(source, inner))
        .or_else(|| binary_and_pair(source, inner))
}

fn amp_pair<'a>(source: &'a SourceFile, inner: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, inner) != Some(b"&") {
        return None;
    }
    Some((call_receiver(inner)?, *argument_nodes(inner).first()?))
}

fn intersection_pair<'a>(source: &'a SourceFile, inner: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, inner) != Some(b"intersection") {
        return None;
    }
    Some((
        call_receiver(inner)?,
        argument_nodes(inner).first().copied()?,
    ))
}

fn binary_and_pair<'a>(source: &'a SourceFile, inner: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if inner.kind() != "binary" || bin_op(source, inner)? != b"&" {
        return None;
    }
    Some((
        inner.child_by_field_name("left")?,
        inner.child_by_field_name("right")?,
    ))
}

pub(super) fn size_on_intersection(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    matches!(
        call_method_name(source, node),
        Some(b"count" | b"length" | b"size")
    ) && pair(source, recv).is_some()
}
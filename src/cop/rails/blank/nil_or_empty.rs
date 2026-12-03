//! `foo.nil? || foo.empty?` → `foo.blank?`

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::{binary_op, replace_hit};

fn empty_side<'a>(source: &SourceFile, right: Node<'a>) -> Option<Node<'a>> {
    if !matches!(right.kind(), "call" | "command") {
        return None;
    }
    if call_method_name(source, right) != Some(b"empty?") {
        return None;
    }
    call_receiver(right)
}

fn nil_eq_recv<'a>(source: &'a SourceFile, left: Node<'a>) -> Option<Node<'a>> {
    let (l, o, r) = binary_op(source, left)?;
    if o != b"==" {
        return None;
    }
    if node_bytes(source, r) == b"nil" {
        Some(l)
    } else if node_bytes(source, l) == b"nil" {
        Some(r)
    } else {
        None
    }
}

fn nil_recv<'a>(source: &'a SourceFile, left: Node<'a>) -> Option<Node<'a>> {
    if matches!(left.kind(), "call" | "command") && call_method_name(source, left) == Some(b"nil?")
    {
        return call_receiver(left);
    }
    nil_eq_recv(source, left).or_else(|| (left.kind() == "unary").then(|| left.named_child(0))?)
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (left, op, right) = binary_op(source, node)?;
    if op != b"||" {
        return None;
    }
    let empty_recv = empty_side(source, right)?;
    let nil = nil_recv(source, left)?;
    if node_bytes(source, nil) != node_bytes(source, empty_recv) {
        return None;
    }
    Some(replace_hit(
        node,
        format!("{}.blank?", node_text(source, nil)),
        &node_text(source, node),
    ))
}

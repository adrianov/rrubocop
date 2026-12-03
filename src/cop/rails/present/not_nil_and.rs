//! `!foo.nil? && !foo.empty?` → `foo.present?`

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::{binary_op, prefer_present, replace_hit, unary_not_call};

fn exists_recv<'a>(source: &'a SourceFile, left: Node<'a>) -> Option<Node<'a>> {
    if let Some(nil_call) = unary_not_call(source, left, b"nil?") {
        return call_receiver(nil_call);
    }
    let (l, o, r) = binary_op(source, left)?;
    (o == b"!=" && node_bytes(source, r) == b"nil").then_some(l)
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (left, op, right) = binary_op(source, node)?;
    if op != b"&&" {
        return None;
    }
    let empty_inner = unary_not_call(source, right, b"empty?")?;
    let empty_recv = call_receiver(empty_inner)?;
    let exists = exists_recv(source, left)?;
    if node_bytes(source, exists) != node_bytes(source, empty_recv) {
        return None;
    }
    // prefer_present needs a blank?-shaped call; build from empty_inner receiver.
    let prefer = format!("{}.present?", node_text(source, exists));
    let _ = prefer_present;
    Some(replace_hit(node, prefer, &node_text(source, node)))
}

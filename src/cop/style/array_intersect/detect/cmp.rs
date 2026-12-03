use tree_sitter::Node;

use super::{bin_op, int_val, mk_hit, Hit};
use crate::cop::shared::{call_receiver, node_text};
use crate::parse::source::SourceFile;

use super::pair;

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let op = bin_op(source, node)?;
    let (straight, inner) = zero_compare(source, op, node)?;
    if !pair::size_on_intersection(source, inner) {
        return None;
    }
    let (l, r) = pair::pair(source, call_receiver(inner)?)?;
    let mut hit = mk_hit(source, node, l, r, straight)?;
    hit.existing = node_text(source, node);
    Some(hit)
}

fn zero_compare<'a>(
    source: &SourceFile,
    op: &[u8],
    node: Node<'a>,
) -> Option<(bool, Node<'a>)> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    match (op, int_val(source, right)) {
        (b">", Some(0)) => Some((true, left)),
        (b"!=", Some(0)) => Some((true, left)),
        (b"==", Some(0)) => Some((false, left)),
        _ => None,
    }
}
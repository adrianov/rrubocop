use tree_sitter::Node;

use super::{dir_call, Hit};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn hit(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if !op_ok(op) {
        return None;
    }
    let (arg, m) = size_arg(source, bin)?;
    if int_lit(source, bin.child_by_field_name("right")?)? != want_size(m) {
        return None;
    }
    Some(Hit {
        start: bin.start_byte(),
        end: bin.end_byte(),
        arg,
        bang: matches!(op, b"!=" | b">"),
    })
}

fn op_ok(op: &[u8]) -> bool {
    matches!(op, b"==" | b"!=" | b">")
}

fn want_size(m: &[u8]) -> i64 {
    if m == b"entries" {
        2
    } else {
        0
    }
}

fn size_arg<'a>(source: &'a SourceFile, bin: Node<'a>) -> Option<(String, &'a [u8])> {
    let left = bin.child_by_field_name("left")?;
    if call_method_name(source, left) != Some(b"size") {
        return None;
    }
    dir_call(source, call_receiver(left)?)
}

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn int_lit(source: &SourceFile, n: Node<'_>) -> Option<i64> {
    if n.kind() != "integer" {
        return None;
    }
    std::str::from_utf8(node_bytes(source, n)).ok()?.parse().ok()
}

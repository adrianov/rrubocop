use tree_sitter::Node;

use super::{dir_call, Hit};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn int_lit(source: &SourceFile, n: Node<'_>) -> Option<i64> {
    (n.kind() == "integer")
        .then(|| std::str::from_utf8(node_bytes(source, n)).ok()?.parse().ok())
        .flatten()
}

fn size_left<'a>(source: &'a SourceFile, bin: Node<'a>) -> Option<(String, &'a [u8])> {
    let left = bin.child_by_field_name("left")?;
    if call_method_name(source, left) != Some(b"size") {
        return None;
    }
    dir_call(source, call_receiver(left)?)
}

pub(super) fn hit(source: &SourceFile, bin: Node<'_>) -> Option<Hit> {
    let op = binary_op(source, bin)?;
    if op != b"==" && op != b"!=" && op != b">" {
        return None;
    }
    let (arg, m) = size_left(source, bin)?;
    let want = if m == b"entries" { 2i64 } else { 0 };
    if int_lit(source, bin.child_by_field_name("right")?)? != want {
        return None;
    }
    Some(Hit {
        start: bin.start_byte(),
        end: bin.end_byte(),
        arg,
        bang: matches!(op, b"!=" | b">"),
    })
}

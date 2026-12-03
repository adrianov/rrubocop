use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::parse::source::SourceFile;

pub(super) fn min_max_nested(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(outer) = call_method_name(source, node) else {
        return false;
    };
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    if recv.kind() != "array" {
        return false;
    }
    let elems: Vec<_> = recv.named_children(&mut recv.walk()).collect();
    if elems.len() != 2 {
        return false;
    }
    let other = if outer == b"min" { b"max" } else { b"min" };
    elems
        .iter()
        .any(|e| nested_pair(source, *e, other))
}

fn nested_pair(source: &SourceFile, elem: Node<'_>, other: &[u8]) -> bool {
    call_method_name(source, elem) == Some(other)
        && call_receiver(elem).is_some_and(|r| {
            r.kind() == "array" && r.named_children(&mut r.walk()).count() == 2
        })
}
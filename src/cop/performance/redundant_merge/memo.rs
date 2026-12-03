//! `each_with_object` memo detection for RedundantMerge.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, named_kids, node_bytes};
use crate::parse::source::SourceFile;

/// Receiver with call / index chains stripped (`a.b[c].d` -> `a`).
fn root_receiver(mut recv: Node<'_>) -> Option<Node<'_>> {
    while matches!(recv.kind(), "call" | "element_reference") {
        recv = call_receiver(recv).or_else(|| recv.child_by_field_name("object"))?;
    }
    Some(recv)
}

/// The `each_with_object` block whose body holds `node`.
fn memo_block<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let block = node
        .parent()
        .filter(|p| matches!(p.kind(), "block_body" | "body_statement"))?
        .parent()?;
    block.parent().filter(|c| call_method_name(source, *c) == Some(b"each_with_object"))?;
    Some(block)
}

/// Memo parameter of the enclosing `each_with_object` block.
fn memo_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let block = memo_block(source, node)?;
    match named_kids(block.child_by_field_name("parameters")?).as_slice() {
        [_, memo] => Some(node_bytes(source, *memo)),
        _ => None,
    }
}

pub fn each_with_object_used(source: &SourceFile, node: Node<'_>, recv: Node<'_>) -> bool {
    root_receiver(recv).is_some_and(|root| {
        root.kind() == "identifier" && memo_name(source, node) == Some(node_bytes(source, root))
    })
}

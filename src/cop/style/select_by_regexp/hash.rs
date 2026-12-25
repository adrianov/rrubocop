//! Hash-creating receiver detection for SelectByRegexp.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver};
use crate::parse::source::SourceFile;

use super::const_named_cbase;

fn direct_hash_call(source: &SourceFile, node: Node<'_>) -> bool {
    let method = call_method_name(source, node);
    if let Some(recv) = call_receiver(node) {
        if const_named_cbase(source, recv, b"Hash")
            && (method == Some(b"new") || method == Some(b"[]"))
        {
            return true;
        }
    }
    method == Some(b"to_h") || method == Some(b"to_hash")
}

fn call_receiver_block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let mut cur = block.walk();
    block
        .children(&mut cur)
        .find(|c| matches!(c.kind(), "call" | "command"))
}

/// `Hash.new { … }` — only the block-wrapped `Hash.new` form counts.
fn block_hash_new(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(call) = call_receiver_block_call(node) else {
        return false;
    };
    let method = call_method_name(source, call);
    call_receiver(call).is_some_and(|recv| const_named_cbase(source, recv, b"Hash"))
        && method == Some(b"new")
}

pub(super) fn creates_hash(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "hash" {
        return true;
    }
    if matches!(node.kind(), "call" | "command") {
        return direct_hash_call(source, node);
    }
    if node.kind() == "block" || node.kind() == "do_block" {
        return block_hash_new(source, node);
    }
    false
}

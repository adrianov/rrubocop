//! Loop ancestors for Performance/CollectionLiteralInLoop.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, call_safe_navigation, node_bytes};
use crate::parse::source::SourceFile;

use super::methods::{listed, ENUM_METHODS};

const KEYWORD_LOOPS: &[&str] = &["while", "until", "for", "while_modifier", "until_modifier"];

fn contains(outer: Node<'_>, inner: Node<'_>) -> bool {
    outer.start_byte() <= inner.start_byte() && inner.end_byte() <= outer.end_byte()
}

fn kernel_loop(source: &SourceFile, call: Node<'_>) -> bool {
    if call_method_name(source, call) != Some(b"loop") || call_safe_navigation(call) {
        return false;
    }
    match call_receiver(call) {
        None => true,
        Some(recv) => recv.kind() == "constant" && node_bytes(source, recv) == b"Kernel",
    }
}

fn block_call(block: Node<'_>) -> Option<Node<'_>> {
    block
        .parent()
        .filter(|p| matches!(p.kind(), "call" | "command" | "command_call"))
}

fn enumerable_block(source: &SourceFile, call: Node<'_>, lit: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, call) else {
        return false;
    };
    if call_safe_navigation(call) || !listed(ENUM_METHODS, method) {
        return false;
    }
    call_receiver(call).is_none_or(|recv| recv.id() != lit.id() && !contains(recv, lit))
}

fn block_is_loop(source: &SourceFile, block: Node<'_>, lit: Node<'_>) -> bool {
    let Some(call) = block_call(block) else {
        return false;
    };
    kernel_loop(source, call) || enumerable_block(source, call, lit)
}

pub(super) fn parent_is_loop(source: &SourceFile, lit: Node<'_>) -> bool {
    let mut cur = lit.parent();
    while let Some(anc) = cur {
        if KEYWORD_LOOPS.contains(&anc.kind()) {
            return true;
        }
        if matches!(anc.kind(), "block" | "do_block") && block_is_loop(source, anc, lit) {
            return true;
        }
        cur = anc.parent();
    }
    false
}

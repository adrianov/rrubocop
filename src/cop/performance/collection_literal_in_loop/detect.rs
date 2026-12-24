//! Offense detection for Performance/CollectionLiteralInLoop.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, call_safe_navigation, named_kids,
};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::literal::recursive_basic;
use super::loops::parent_is_loop;
use super::methods::{listed, ARRAY_METHODS, BIN_SENDS, HASH_METHODS};
use crate::cop::performance::util::{binary_op, index_args, Hit};

const ARRAY_KINDS: &[&str] = &["array", "string_array", "symbol_array"];

struct SendLike<'a> {
    recv: Node<'a>,
    method: &'a [u8],
    args: Vec<Node<'a>>,
}

fn is_array(node: Node<'_>) -> bool {
    ARRAY_KINDS.contains(&node.kind())
}

fn is_hash(node: Node<'_>) -> bool {
    node.kind() == "hash"
}

fn literal_size(node: Node<'_>) -> usize {
    named_kids(node)
        .iter()
        .filter(|c| c.kind() != "comment")
        .count()
}

fn send_like<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<SendLike<'a>> {
    match node.kind() {
        "call" | "command" | "command_call" => call_send(source, node),
        "element_reference" => Some(SendLike {
            recv: node.child_by_field_name("object")?,
            method: b"[]",
            args: index_args(node),
        }),
        "binary" => binary_send(source, node),
        _ => None,
    }
}

fn call_send<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<SendLike<'a>> {
    if call_safe_navigation(node) {
        return None;
    }
    Some(SendLike {
        recv: call_receiver(node)?,
        method: call_method_name(source, node)?,
        args: argument_nodes(node),
    })
}

fn binary_send<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<SendLike<'a>> {
    let method = binary_op(source, node).filter(|op| listed(BIN_SENDS, op))?;
    Some(SendLike {
        recv: node.child_by_field_name("left")?,
        method,
        args: vec![node.child_by_field_name("right")?],
    })
}

fn allowed_method(lit: Node<'_>, method: &[u8]) -> bool {
    (is_array(lit) && listed(ARRAY_METHODS, method))
        || (is_hash(lit) && listed(HASH_METHODS, method))
}

fn kids_plain_str(node: Node<'_>) -> bool {
    named_kids(node)
        .iter()
        .all(|c| matches!(c.kind(), "string_content" | "escape_sequence"))
}

fn plain_str(node: Node<'_>) -> bool {
    matches!(node.kind(), "string" | "character") && kids_plain_str(node)
}

fn optimized_arg(source: &SourceFile, mut arg: Node<'_>) -> bool {
    loop {
        if !matches!(arg.kind(), "call" | "command" | "command_call") {
            return plain_str(arg)
                || matches!(arg.kind(), "self" | "instance_variable" | "identifier");
        }
        if call_safe_navigation(arg) || !argument_nodes(arg).is_empty() {
            return false;
        }
        match call_receiver(arg) {
            Some(recv) => arg = recv,
            None => return call_method_name(source, arg).is_some(),
        }
    }
}

fn optimized_include(
    source: &SourceFile,
    config: &CopConfig,
    lit: Node<'_>,
    method: &[u8],
    args: &[Node<'_>],
) -> bool {
    config.get_f64("TargetRubyVersion", 2.7) >= 3.4
        && is_array(lit)
        && method == b"include?"
        && args.len() == 1
        && optimized_arg(source, args[0])
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let send = send_like(source, node)?;
    if !allowed_method(send.recv, send.method) {
        return None;
    }
    if literal_size(send.recv) < config.get_usize("MinSize", 1) {
        return None;
    }
    if !recursive_basic(source, send.recv) || !parent_is_loop(source, send.recv) {
        return None;
    }
    if optimized_include(source, config, send.recv, send.method, &send.args) {
        return None;
    }
    let class = if is_array(send.recv) { "Array" } else { "Hash" };
    let msg = format!(
        "Avoid immutable {class} literals in loops. It is better to extract it into a local variable or a constant."
    );
    Some(Hit::node(send.recv, msg))
}

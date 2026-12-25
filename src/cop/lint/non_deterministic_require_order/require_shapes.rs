//! Require-call shape matchers for Lint/NonDeterministicRequireOrder.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, for_each_descendant, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn is_numbered_name(name: &[u8]) -> bool {
    name.len() >= 2 && name[0] == b'_' && name[1..].iter().all(|b| b.is_ascii_digit())
}

pub(super) fn is_numbered_require(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command" | "command_call")
        && call_method_name(source, node)
            .is_some_and(|m| m == b"require" || m == b"require_relative")
        && node.child_by_field_name("receiver").is_none()
        && matches!(argument_nodes(node).as_slice(), [arg]
            if arg.kind() == "identifier" && is_numbered_name(node_bytes(source, *arg)))
}

pub(super) fn is_require_of(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    if !matches!(node.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let Some(meth) = call_method_name(source, node) else {
        return false;
    };
    if meth != b"require" && meth != b"require_relative" {
        return false;
    }
    if node.child_by_field_name("receiver").is_some() {
        return false;
    }
    matches!(argument_nodes(node).as_slice(), [arg]
        if arg.kind() == "identifier" && node_bytes(source, *arg) == name)
}

pub(super) fn requires_param(source: &SourceFile, statements: &[Node<'_>], name: &[u8]) -> bool {
    statements.iter().any(|stmt| {
        let mut found = false;
        for_each_descendant(*stmt, |n| {
            if !found && is_require_of(source, n, name) {
                found = true;
            }
        });
        found
    })
}

/// Ruby 3 numbered-parameter block without a parameters node: `Dir[x].each { require _1 }`.
pub(super) fn has_numbered_require(source: &SourceFile, statements: &[Node<'_>]) -> bool {
    statements.iter().any(|stmt| {
        let mut found = false;
        for_each_descendant(*stmt, |n| {
            if !found && is_numbered_require(source, n) {
                found = true;
            }
        });
        found
    })
}




/// `&method(:require)` / `&method(:require_relative)` block argument.
pub(super) fn require_method_pass(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "block_argument" {
        return false;
    }
    let Some(inner) = node.named_child(0) else {
        return false;
    };
    matches!(inner.kind(), "call" | "command" | "command_call")
        && call_method_name(source, inner) == Some(b"method".as_slice())
        && crate::cop::shared::call_receiver(inner).is_none()
        && matches!(argument_nodes(inner).as_slice(), [arg]
            if arg.kind() == "simple_symbol"
                && matches!(node_bytes(source, *arg), b":require" | b":require_relative"))
}

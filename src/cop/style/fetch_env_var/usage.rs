//! Allowable-use classification for a flagged `ENV[...]` node.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

use super::condition::{is_comparison, same_nodes, used_in_condition};

pub fn allowable_use(source: &SourceFile, node: Node<'_>) -> bool {
    if used_as_flag(source, node) || message_chained_with_dot(source, node) || assigned(node) {
        return true;
    }
    if or_lhs(source, node) {
        return true;
    }
    enclosing_condition(node)
        .is_some_and(|cond| used_if_condition_in_body(source, node, cond))
}

fn used_if_condition_in_body(source: &SourceFile, node: Node<'_>, condition: Node<'_>) -> bool {
    if same_nodes(source, condition, node) {
        return true;
    }
    used_in_condition(source, node, condition)
}

/// Nearest `if`-like ancestor's condition, if any.
fn enclosing_condition<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(parent.kind(), "if" | "unless" | "if_modifier" | "unless_modifier") {
            return parent.child_by_field_name("condition");
        }
        cur = parent;
    }
    None
}

fn used_as_flag(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if parent.kind() == "unary" {
        return true;
    }
    is_comparison(source, parent)
}

fn message_chained_with_dot(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let recv_is_node = parent
        .child_by_field_name("receiver")
        .is_some_and(|r| r.id() == node.id());
    if !recv_is_node {
        return false;
    }
    parent
        .child_by_field_name("operator")
        .map(|op| node_bytes(source, op) == b"." || node_bytes(source, op) == b"&.")
        .unwrap_or(false)
}

fn assigned(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !matches!(parent.kind(), "assignment" | "operator_assignment") {
        return false;
    }
    parent
        .child_by_field_name("left")
        .is_some_and(|l| l.id() == node.id())
}

/// Parent chain treating `or` and `||` binaries uniformly.
fn or_parent_kind(source: &SourceFile, parent: Node<'_>) -> bool {
    parent.kind() == "or"
        || (parent.kind() == "binary"
            && parent
                .child_by_field_name("operator")
                .is_some_and(|op| node_bytes(source, op) == b"||"))
}

fn or_lhs(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !or_parent_kind(source, parent) {
        return false;
    }
    let lhs_is_node = parent
        .child_by_field_name("left")
        .is_some_and(|l| l.id() == node.id());
    let parent_is_or = parent
        .parent()
        .is_some_and(|pp| or_parent_kind(source, pp));
    lhs_is_node || parent_is_or
}


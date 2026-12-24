//! RuboCop `recursive_basic_literal?` over tree-sitter nodes.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, call_safe_navigation, named_kids, node_bytes,
};
use crate::parse::source::SourceFile;

use super::methods::{listed, LOGIC_OPS, RECURSE_OPS};
use crate::cop::performance::util::binary_op;

const COMPOSITE: &[&str] = &[
    "array",
    "hash",
    "pair",
    "string_array",
    "symbol_array",
    "range",
    "regex",
    "string",
    "delimited_symbol",
    "chained_string",
    "parenthesized_statements",
    "subshell",
    "interpolation",
    "heredoc_beginning",
];
const LEAVES: &[&str] = &[
    "integer",
    "float",
    "complex",
    "rational",
    "true",
    "false",
    "nil",
    "simple_symbol",
    "hash_key_symbol",
    "bare_symbol",
    "character",
    "string_content",
    "escape_sequence",
    "bare_string",
];

fn kids_basic(source: &SourceFile, node: Node<'_>) -> bool {
    named_kids(node)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .all(|c| recursive_basic(source, c))
}

fn binary_basic(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(op) = binary_op(source, node) else {
        return false;
    };
    if listed(LOGIC_OPS, op) {
        return kids_basic(source, node);
    }
    listed(RECURSE_OPS, op) && kids_basic(source, node)
}

fn unary_basic(source: &SourceFile, node: Node<'_>) -> bool {
    let bang = node.kind() == "not"
        || node
            .child_by_field_name("operator")
            .is_some_and(|op| node_bytes(source, op) == b"!");
    bang && node
        .child_by_field_name("operand")
        .or_else(|| named_kids(node).into_iter().next())
        .is_some_and(|n| recursive_basic(source, n))
}

fn call_basic(source: &SourceFile, node: Node<'_>) -> bool {
    if call_safe_navigation(node) {
        return false;
    }
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    (listed(RECURSE_OPS, method) || method == b"!")
        && call_receiver(node).is_some_and(|r| recursive_basic(source, r))
        && argument_nodes(node)
            .iter()
            .all(|a| recursive_basic(source, *a))
}

pub(super) fn recursive_basic(source: &SourceFile, node: Node<'_>) -> bool {
    if LEAVES.contains(&node.kind()) {
        return true;
    }
    if COMPOSITE.contains(&node.kind()) {
        return kids_basic(source, node);
    }
    match node.kind() {
        "binary" => binary_basic(source, node),
        "unary" | "not" => unary_basic(source, node),
        "call" | "command" | "command_call" => call_basic(source, node),
        _ => false,
    }
}

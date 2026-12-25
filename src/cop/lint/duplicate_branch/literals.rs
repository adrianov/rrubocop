//! Literal-branch classification for Lint/DuplicateBranch.

use tree_sitter::Node;

pub(super) const LITERAL_KINDS: &[&str] = &[
    "string",
    "integer",
    "float",
    "simple_symbol",
    "symbol",
    "delimited_symbol",
    "character",
    "true",
    "false",
    "nil",
    "array",
    "hash",
    "range",
    "regex",
];

pub(super) fn has_interpolation(node: Node<'_>) -> bool {
    if node.kind() == "interpolation" {
        return true;
    }
    let mut cur = node.walk();
    node.children(&mut cur).any(has_interpolation)
}

pub(super) fn is_basic_literal(node: Node<'_>) -> bool {
    match node.kind() {
        "integer" | "float" | "true" | "false" | "nil" | "string_content" => true,
        "string" | "simple_symbol" | "symbol" | "delimited_symbol" | "character" => {
            !has_interpolation(node)
        }
        _ => false,
    }
}

/// Unwraps `then`/`else` clause wrappers to the single body expression.
pub(super) fn unwrap_clause(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        let kids: Vec<_> = node.named_children(&mut cur).collect();
        if kids.len() == 1 {
            return kids[0];
        }
    }
    node
}

pub(super) fn is_const_branch(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn all_basic(node: Node<'_>, ignore_const: bool) -> bool {
    if node.kind() == "pair" || is_basic_literal(node) {
        return true;
    }
    if ignore_const && is_const_branch(node) {
        return true;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .all(|c| all_basic(c, ignore_const))
}

/// Composite literal: every descendant must be a basic literal (or a hash
/// pair / constant when ignoring constants).
pub(super) fn literal_branch(node: Node<'_>, ignore_const: bool) -> bool {
    if !LITERAL_KINDS.contains(&node.kind()) {
        return false;
    }
    if is_basic_literal(node) {
        return true;
    }
    all_basic(node, ignore_const)
}

//! Autocorrect helpers for Style/IfWithSemicolon.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::branches::{
    condition_text, else_branch, else_is_if_or_begin, has_masgn_or_block, then_body,
};

pub(super) fn ternary_replacement(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if else_is_if_or_begin(node) || has_masgn_or_block(node) {
        return None;
    }
    Some(format_ternary(source, node))
}

fn format_ternary(source: &SourceFile, node: Node<'_>) -> String {
    let cond = condition_text(source, node);
    let then_code = branch_src(source, then_body(node));
    let else_code = branch_src(source, else_branch(node));
    if node.kind() == "unless" {
        format!("{cond} ? {else_code} : {then_code}")
    } else {
        format!("{cond} ? {then_code} : {else_code}")
    }
}

fn branch_src(source: &SourceFile, node: Option<Node<'_>>) -> String {
    node.map(|n| node_text(source, n))
        .unwrap_or_else(|| "nil".to_string())
}

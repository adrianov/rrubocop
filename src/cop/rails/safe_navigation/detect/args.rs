//! Argument helpers for SafeNavigation.

use tree_sitter::Node;

pub(super) use crate::cop::shared::argument_nodes;
use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

pub(super) fn sym_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(node_text(source, node).trim_start_matches(':').to_string()),
        "symbol" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

pub(super) fn block_pass_sym(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "block_pass" {
        return None;
    }
    sym_name(source, node.named_child(0)?)
}

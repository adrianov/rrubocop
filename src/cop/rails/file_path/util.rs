//! Shared FilePath helpers.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, node_text};
use crate::parse::source::SourceFile;

pub(super) fn is_rails_root(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"root")
        && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Rails"))
}

pub(super) fn str_content(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|n| n.kind() == "string_content")
        .map(|c| node_text(source, c))
}

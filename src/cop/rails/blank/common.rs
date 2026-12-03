//! Shared helpers for Rails/Blank.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, node_text};
use crate::parse::source::SourceFile;

use super::super::util::Hit;

pub(super) fn cfg_bool(config: &crate::cop::CopConfig, key: &str) -> bool {
    config
        .options
        .get(key)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

pub(super) fn unary_not_call<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    method: &[u8],
) -> Option<Node<'a>> {
    if node.kind() != "unary" || !node_bytes(source, node).starts_with(b"!") {
        return None;
    }
    let inner = node.named_child(0)?;
    if !matches!(inner.kind(), "call" | "command") {
        return None;
    }
    (call_method_name(source, inner) == Some(method)).then_some(inner)
}

pub(super) fn prefer_blank(source: &SourceFile, present_call: Node<'_>) -> String {
    match call_receiver(present_call) {
        Some(r) => format!("{}.blank?", node_text(source, r)),
        None => "blank?".into(),
    }
}

pub(super) fn replace_hit(node: Node<'_>, prefer: String, current: &str) -> Hit {
    Hit::node(node, format!("Use `{prefer}` instead of `{current}`.")).edit(
        node.start_byte(),
        node.end_byte(),
        prefer,
    )
}

pub(super) fn in_blank_method(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "method" {
            return n
                .child_by_field_name("name")
                .is_some_and(|name| node_bytes(source, name) == b"blank?");
        }
        p = n.parent();
    }
    false
}

pub(super) fn binary_op<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    if node.kind() != "binary" {
        return None;
    }
    let mut cur = node.walk();
    let kids: Vec<_> = node.children(&mut cur).collect();
    (kids.len() >= 3).then(|| (kids[0], node_bytes(source, kids[1]), kids[2]))
}

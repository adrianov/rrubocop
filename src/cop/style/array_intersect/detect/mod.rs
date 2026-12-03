//! Detection helpers for Style/ArrayIntersect.

mod block;
mod call;
mod cmp;
mod pair;

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) struct Hit {
    pub start: usize,
    pub end: usize,
    pub existing: String,
    pub replacement: String,
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    match node.kind() {
        "block" => block::offense(source, node),
        "binary" => cmp::offense(source, node),
        "call" | "command" | "command_call" => call::offense(source, node, config),
        _ => None,
    }
}

pub(super) fn mk_hit(
    source: &SourceFile,
    node: Node<'_>,
    l: Node<'_>,
    r: Node<'_>,
    straight: bool,
) -> Option<Hit> {
    use crate::cop::shared::node_text;
    let bang = if straight { "" } else { "!" };
    let rep = format!(
        "{bang}{}.intersect?({})",
        node_text(source, l),
        node_text(source, r)
    );
    Some(Hit {
        start: node.start_byte(),
        end: node.end_byte(),
        existing: node_text(source, node),
        replacement: rep,
    })
}

pub(super) fn straight(method: &[u8]) -> bool {
    matches!(method, b"any?" | b"present?" | b"positive?" | b"!=" | b">")
}

pub(super) fn pred(method: &[u8], config: &CopConfig) -> bool {
    matches!(method, b"any?" | b"empty?" | b"none?")
        || (config.get_bool("ActiveSupportExtensionsEnabled", false)
            && matches!(method, b"present?" | b"blank?"))
}

pub(super) fn unwrap<'a>(node: Node<'a>) -> Node<'a> {
    match node.kind() {
        "begin" | "parenthesized_statements" => {
            let mut cur = node.walk();
            node.named_children(&mut cur).next().unwrap_or(node)
        }
        _ => node,
    }
}

pub(super) fn bin_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

pub(super) fn int_val(source: &SourceFile, n: Node<'_>) -> Option<i64> {
    if n.kind() != "integer" {
        return None;
    }
    std::str::from_utf8(node_bytes(source, n)).ok()?.parse().ok()
}
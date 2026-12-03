//! `unless foo.present?` → `if foo.blank?`

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::prefer_blank;

fn present_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    matches!(node.kind(), "call" | "command")
        .then_some(node)
        .filter(|n| call_method_name(source, *n) == Some(b"present?"))
}

fn condition_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "unless" => node.child_by_field_name("condition").or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur).next()
        }),
        "unless_modifier" => {
            let mut cur = node.walk();
            node.named_children(&mut cur).last()
        }
        _ => None,
    }
}

fn unless_kw<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| node_bytes(source, *c) == b"unless")
}

fn range(source: &SourceFile, node: Node<'_>, present: Node<'_>) -> (usize, usize) {
    let kw = unless_kw(source, node);
    let is_mod = node.kind() == "unless_modifier";
    let start = if is_mod {
        kw.map(|k| k.start_byte()).unwrap_or(node.start_byte())
    } else {
        node.start_byte()
    };
    let end = if is_mod {
        node.end_byte()
    } else {
        present.end_byte()
    };
    (start, end)
}

fn hit_for(
    source: &SourceFile,
    node: Node<'_>,
    present: Node<'_>,
    prefer: String,
) -> Option<Hit> {
    let (start, end) = range(source, node, present);
    let current = String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned();
    let kw = unless_kw(source, node)?;
    Some(
        Hit::new(
            start,
            end,
            format!("Use `if {prefer}` instead of `{current}`."),
        )
        .edit(kw.start_byte(), kw.end_byte(), "if")
        .edit(present.start_byte(), present.end_byte(), prefer),
    )
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let present = present_call(source, condition_of(node)?)?;
    hit_for(source, node, present, prefer_blank(source, present))
}

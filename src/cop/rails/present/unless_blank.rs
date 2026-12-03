//! `unless foo.blank?` → `if foo.present?`

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::prefer_present;

fn blank_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    matches!(node.kind(), "call" | "command")
        .then_some(node)
        .filter(|n| call_method_name(source, *n) == Some(b"blank?"))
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

fn range(source: &SourceFile, node: Node<'_>, blank: Node<'_>) -> (usize, usize) {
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
        blank.end_byte()
    };
    (start, end)
}

fn hit_for(
    source: &SourceFile,
    node: Node<'_>,
    blank: Node<'_>,
    prefer: String,
) -> Option<Hit> {
    let (start, end) = range(source, node, blank);
    let current = String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned();
    let kw = unless_kw(source, node)?;
    Some(
        Hit::new(
            start,
            end,
            format!("Use `if {prefer}` instead of `{current}`."),
        )
        .edit(kw.start_byte(), kw.end_byte(), "if")
        .edit(blank.start_byte(), blank.end_byte(), prefer),
    )
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let blank = blank_call(source, condition_of(node)?)?;
    hit_for(source, node, blank, prefer_present(source, blank))
}

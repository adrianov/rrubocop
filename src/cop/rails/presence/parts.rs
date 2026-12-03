//! Condition / then / else extraction and presence chain helpers.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text,
};
use crate::parse::source::SourceFile;

fn unary_not<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() == "unary" && node_bytes(source, node).starts_with(b"!") {
        node.named_child(0)
    } else {
        None
    }
}

pub(super) fn present_or_blank<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, bool)> {
    // returns (receiver_node_of_present/blank call, is_blank_style)
    if let Some(inner) = unary_not(source, node) {
        if matches!(inner.kind(), "call" | "command") {
            match call_method_name(source, inner) {
                Some(b"present?") => return call_receiver(inner).map(|r| (r, true)),
                Some(b"blank?") => return call_receiver(inner).map(|r| (r, false)),
                _ => {}
            }
        }
    }
    if matches!(node.kind(), "call" | "command") {
        match call_method_name(source, node) {
            Some(b"blank?") => return call_receiver(node).map(|r| (r, true)),
            Some(b"present?") => return call_receiver(node).map(|r| (r, false)),
            _ => {}
        }
    }
    None
}

pub(super) fn same_source(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    node_bytes(source, a) == node_bytes(source, b)
}

fn ternary_parts<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>, Option<Node<'a>>)> {
    let mut cur = node.walk();
    let kids: Vec<_> = node.named_children(&mut cur).collect();
    (kids.len() >= 3).then(|| (kids[0], kids[1], Some(kids[2])))
}

fn then_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|n| n.kind() == "then")
        .and_then(|t| {
            let mut c = t.walk();
            t.named_children(&mut c).next()
        })
}

fn second_named<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).nth(1)
}

fn consequence_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("consequence")
        .or_else(|| then_body(node))
        .or_else(|| second_named(node))
}

fn alternative_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("alternative").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .find(|n| n.kind() == "else")
            .and_then(|e| {
                let mut c = e.walk();
                e.named_children(&mut c).next()
            })
    })
}

pub(super) fn if_parts<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>, Option<Node<'a>>)> {
    if !matches!(
        node.kind(),
        "if" | "unless" | "if_modifier" | "unless_modifier" | "ternary" | "conditional"
    ) {
        return None;
    }
    if matches!(node.kind(), "ternary" | "conditional") {
        return ternary_parts(node);
    }
    let cond = node.child_by_field_name("condition").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).next()
    })?;
    Some((cond, consequence_of(node)?, alternative_of(node)))
}

fn simple_method(method: &[u8]) -> bool {
    method
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'?' || *b == b'!')
}

fn method_on_recv<'a>(
    source: &'a SourceFile,
    recv: Node<'_>,
    expr: Node<'_>,
) -> Option<&'a [u8]> {
    if !matches!(expr.kind(), "call" | "command") {
        return None;
    }
    if !call_receiver(expr).is_some_and(|r| same_source(source, recv, r)) {
        return None;
    }
    let method = call_method_name(source, expr)?;
    (simple_method(method) && argument_nodes(expr).is_empty()).then_some(method)
}

fn chain_call(source: &SourceFile, recv: Node<'_>, expr: Node<'_>) -> Option<String> {
    let method = method_on_recv(source, recv, expr)?;
    let m = std::str::from_utf8(method).ok()?;
    Some(format!("{}.presence&.{m}", node_text(source, recv)))
}

pub(super) fn recv_chain_end(source: &SourceFile, recv: Node<'_>, expr: Node<'_>) -> Option<String> {
    if same_source(source, recv, expr) {
        return Some(format!("{}.presence", node_text(source, recv)));
    }
    chain_call(source, recv, expr)
}

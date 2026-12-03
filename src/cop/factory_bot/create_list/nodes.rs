//! Node predicates for CreateList.

use tree_sitter::Node;

use crate::cop::factory_bot::support::call_args;
use crate::cop::shared::{call_method_name, named_kids, node_bytes, node_text};
use crate::parse::source::SourceFile;

pub(super) fn factory_call(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command") {
        return false;
    }
    call_method_name(source, node) == Some(b"create")
        && call_args(node).into_iter().next().is_some_and(|a| a.is_sym())
}

fn contains_ident(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    if node.kind() == "identifier" && node_bytes(source, node) == name {
        return true;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| contains_ident(source, c, name))
}

pub(super) fn block_uses_arg(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(first) = block
        .child_by_field_name("parameters")
        .and_then(|p| named_kids(p).into_iter().next())
    else {
        return false;
    };
    first.kind() == "identifier"
        && block
            .child_by_field_name("body")
            .is_some_and(|body| contains_ident(source, body, node_bytes(source, first)))
}

fn node_has_call(node: Node<'_>) -> bool {
    if matches!(
        node.kind(),
        "call" | "command" | "command_call" | "identifier"
    ) {
        return true;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur).any(node_has_call)
}

pub(super) fn create_has_call_arg(create: Node<'_>) -> bool {
    call_args(create)
        .iter()
        .skip(1)
        .any(|a| a.nodes.iter().any(|n| node_has_call(*n)))
}

pub(super) fn only_factory<'a>(source: &'a SourceFile, body: Node<'a>) -> Option<Node<'a>> {
    let body = if body.kind() == "block_body" {
        let mut cur = body.walk();
        body.named_children(&mut cur).next()?
    } else {
        body
    };
    match body.kind() {
        "call" | "command" if factory_call(source, body) => Some(body),
        "block" | "do_block" => {
            let mut cur = body.walk();
            let call = body
                .named_children(&mut cur)
                .find(|c| matches!(c.kind(), "call" | "command"))?;
            factory_call(source, call).then_some(call)
        }
        _ => None,
    }
}

fn all_same_create(source: &SourceFile, kids: &[Node<'_>]) -> bool {
    let first = node_text(source, kids[0]);
    kids.iter()
        .all(|k| factory_call(source, *k) && node_text(source, *k) == first)
}

pub(super) fn same_creates(source: &SourceFile, array: Node<'_>) -> Option<usize> {
    let kids: Vec<_> = named_kids(array)
        .into_iter()
        .filter(|n| n.kind() != "comment")
        .collect();
    (kids.len() >= 2 && all_same_create(source, &kids)).then_some(kids.len())
}

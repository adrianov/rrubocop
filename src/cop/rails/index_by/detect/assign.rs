//! each_with_object assignment pattern for IndexBy.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn empty_hash_arg(node: Node<'_>) -> bool {
    argument_nodes(node)
        .first()
        .is_some_and(|a| a.kind() == "hash" && a.named_child_count() == 0)
}

pub(super) fn block_params<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<(&'a [u8], &'a [u8])> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let ids: Vec<_> = params
        .named_children(&mut cur)
        .filter(|n| n.kind() == "identifier")
        .collect();
    (ids.len() == 2).then(|| (node_bytes(source, ids[0]), node_bytes(source, ids[1])))
}

fn block_body(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .find(|n| matches!(n.kind(), "block_body" | "body_statement" | "assignment"))
    })
}

pub(super) fn first_assign(node: Node<'_>) -> Option<Node<'_>> {
    let body = block_body(node)?;
    if body.kind() == "assignment" {
        return Some(body);
    }
    let mut cur = body.walk();
    body.named_children(&mut cur)
        .next()
        .filter(|n| n.kind() == "assignment")
}

fn key_uses_memo(source: &SourceFile, key: Node<'_>, memo: &[u8]) -> bool {
    let mut uses_memo = false;
    crate::cop::shared::for_each_descendant(key, |n| {
        if n.kind() == "identifier" && node_bytes(source, n) == memo {
            uses_memo = true;
        }
    });
    uses_memo
}

fn elem_ref_parts<'a>(left: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if left.kind() != "element_reference" {
        return None;
    }
    Some((left.named_child(0)?, left.named_child(1)?))
}

fn assign_sides<'a>(body: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if body.kind() != "assignment" {
        return None;
    }
    Some((
        body.child_by_field_name("left")?,
        body.child_by_field_name("right")?,
    ))
}

fn right_is_el(source: &SourceFile, right: Node<'_>, el: &[u8]) -> bool {
    right.kind() == "identifier" && node_bytes(source, right) == el
}

fn memo_obj(source: &SourceFile, obj: Node<'_>, memo: &[u8]) -> bool {
    obj.kind() == "identifier" && node_bytes(source, obj) == memo
}

fn key_ok(source: &SourceFile, key: Node<'_>, el: &[u8], memo: &[u8]) -> bool {
    !(key.kind() == "identifier" && node_bytes(source, key) == el) && !key_uses_memo(source, key, memo)
}

pub(super) fn assignment_body<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    el: &[u8],
    memo: &[u8],
) -> Option<Node<'a>> {
    let (left, right) = assign_sides(body)?;
    if !right_is_el(source, right, el) {
        return None;
    }
    let (obj, key) = elem_ref_parts(left)?;
    (memo_obj(source, obj, memo) && key_ok(source, key, el, memo)).then_some(key)
}

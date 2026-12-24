//! Shared `sort { |a, b| a <=> b }` / `_1 <=> _2` detection.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, method_node, named_kids, node_bytes};
use crate::parse::source::SourceFile;

use super::util::{block_of, sole_stmt};

pub(super) struct SortCmp<'a> {
    pub send: Node<'a>,
    pub block: Node<'a>,
    pub ascending: bool,
}

fn body_cmp<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(&'a [u8], &'a [u8])> {
    spaceship_idents(source, sole_stmt(block)?)
}

fn spaceship_idents<'a>(source: &'a SourceFile, stmt: Node<'a>) -> Option<(&'a [u8], &'a [u8])> {
    let (left, right) = spaceship_sides(source, stmt)?;
    ident_pair(source, left, right)
}

fn spaceship_sides<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    (stmt.kind() == "binary").then_some(())?;
    let op = stmt.child_by_field_name("operator")?;
    (node_bytes(source, op) == b"<=>").then_some(())?;
    Some((
        stmt.child_by_field_name("left")?,
        stmt.child_by_field_name("right")?,
    ))
}

fn ident_pair<'a>(source: &'a SourceFile, left: Node<'_>, right: Node<'_>) -> Option<(&'a [u8], &'a [u8])> {
    (left.kind() == "identifier" && right.kind() == "identifier")
        .then_some((node_bytes(source, left), node_bytes(source, right)))
}

fn named_vars<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(&'a [u8], &'a [u8])> {
    let params = block.child_by_field_name("parameters")?;
    match named_kids(params).as_slice() {
        [a, b] if a.kind() == "identifier" && b.kind() == "identifier" => {
            Some((node_bytes(source, *a), node_bytes(source, *b)))
        }
        _ => None,
    }
}

pub(super) fn sort_cmp<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<SortCmp<'a>> {
    if call_method_name(source, node) != Some(b"sort") || !argument_nodes(node).is_empty() {
        return None;
    }
    let block = block_of(node)?;
    let (left, right) = body_cmp(source, block)?;
    let ascending = cmp_order(source, block, left, right)?;
    Some(SortCmp {
        send: node,
        block,
        ascending,
    })
}

fn cmp_order(source: &SourceFile, block: Node<'_>, left: &[u8], right: &[u8]) -> Option<bool> {
    if let Some((a, b)) = named_vars(source, block) {
        return pair_order(left, right, a, b);
    }
    pair_order(left, right, b"_1", b"_2")
}

fn pair_order(left: &[u8], right: &[u8], first: &[u8], second: &[u8]) -> Option<bool> {
    if left == first && right == second {
        Some(true)
    } else if left == second && right == first {
        Some(false)
    } else {
        None
    }
}

pub(super) fn sort_range(cmp: &SortCmp<'_>) -> Option<(usize, usize)> {
    Some((method_node(cmp.send)?.start_byte(), cmp.block.end_byte()))
}

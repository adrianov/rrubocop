//! Numbered block-parameter detection (`_1`, `_2`, …) for RuboCop parity.

use tree_sitter::Node;

use super::for_each_descendant;
use super::node_util::{child_kind, node_bytes};
use crate::parse::source::SourceFile;

fn is_numbered_param(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "identifier" {
        return false;
    }
    let b = node_bytes(source, node);
    b.len() >= 2 && b[0] == b'_' && b[1..].iter().all(u8::is_ascii_digit)
}

fn params_have_num(source: &SourceFile, params: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(params, |n| {
        if !found && is_numbered_param(source, n) {
            found = true;
        }
    });
    found
}

fn walk_own(source: &SourceFile, node: Node<'_>, found: &mut bool) {
    if *found {
        return;
    }
    if is_numbered_param(source, node) {
        *found = true;
        return;
    }
    if matches!(node.kind(), "block" | "do_block" | "lambda") {
        return;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk_own(source, child, found);
    }
}

/// `_N` in this block's body only — nested blocks/lambdas are skipped.
fn own_body_has_num(source: &SourceFile, node: Node<'_>) -> bool {
    let mut found = false;
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if matches!(child.kind(), "block" | "do_block" | "lambda") {
            continue;
        }
        walk_own(source, child, &mut found);
    }
    found
}

/// True if `node` is itself a numbered-parameter block (`{ _1... }`).
/// Nested numblocks inside a named-parameter block do not count (RuboCop parity).
pub fn has_numblock_param(source: &SourceFile, node: Node<'_>) -> bool {
    if let Some(params) = node
        .child_by_field_name("parameters")
        .or_else(|| child_kind(node, "block_parameters"))
    {
        return params_have_num(source, params);
    }
    own_body_has_num(source, node)
}

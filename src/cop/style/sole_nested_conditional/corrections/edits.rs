//! Byte-level edit primitives for SoleNestedConditional corrections.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub(super) type Edit = (usize, usize, String);

pub(super) fn end_keyword<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| !c.is_named() && node_bytes(source, *c) == b"end")
        .last()
}

pub(super) fn line_bounds(source: &SourceFile, offset: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut start = offset;
    while start > 0 && bytes[start - 1] != b'\n' {
        start -= 1;
    }
    let mut end = offset.min(bytes.len().saturating_sub(1));
    while end < bytes.len() && bytes[end] != b'\n' {
        end += 1;
    }
    (start, (end + 1).min(bytes.len()))
}

pub(super) fn walk_space_right(bytes: &[u8], mut end: usize) -> usize {
    while end < bytes.len() && (bytes[end] == b' ' || bytes[end] == b'\t') {
        end += 1;
    }
    end
}

/// unless → if on the outer keyword (skip when already rewritten).
pub(super) fn rewrite_outer_keyword(
    node: Node<'_>,
    edits: &mut Vec<Edit>,
    corrected: &mut Vec<usize>,
) {
    if matches!(node.kind(), "unless") && !corrected.contains(&node.id()) {
        edits.push((
            node.start_byte(),
            node.start_byte() + b"unless".len(),
            "if".into(),
        ));
        corrected.push(node.id());
    }
}

/// Inner keyword unless → if (skip when already rewritten).
pub(super) fn rewrite_branch_keyword(
    branch: Node<'_>,
    edits: &mut Vec<Edit>,
    corrected: &mut Vec<usize>,
) {
    if matches!(branch.kind(), "unless_modifier") && !corrected.contains(&branch.id()) {
        edits.push((
            branch.start_byte(),
            branch.start_byte() + b"unless".len(),
            "if".into(),
        ));
        corrected.push(branch.id());
    }
}

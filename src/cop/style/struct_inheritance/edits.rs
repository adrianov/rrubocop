//! Byte-edit builders for StructInheritance.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

use super::anonymous_tokens;

fn line_bounds(source: &SourceFile, offset: usize) -> (usize, usize) {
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

fn is_hspace(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

/// Surrounding horizontal space of a token (`range_with_surrounding_space`,
/// `newlines: false`).
fn hspace_span(source: &SourceFile, start: usize, end: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut lo = start;
    while lo > 0 && is_hspace(bytes[lo - 1]) {
        lo -= 1;
    }
    let mut hi = end;
    while hi < bytes.len() && is_hspace(bytes[hi]) {
        hi += 1;
    }
    (lo, hi)
}

/// `class ` keyword with surrounding space, up to the class name.
fn keyword_edit(source: &SourceFile, node: Node<'_>, bytes: &[u8]) -> (usize, usize, String) {
    let class_kw = anonymous_tokens(source, node, b"class")
        .into_iter()
        .next()
        .unwrap_or(node);
    let name = node.child_by_field_name("name").unwrap_or(class_kw);
    let (kw_start, kw_end) = hspace_span(source, class_kw.start_byte(), class_kw.end_byte());
    let mut kw_end = kw_end;
    while kw_end < name.start_byte() && is_hspace(bytes[kw_end]) {
        kw_end += 1;
    }
    (kw_start, kw_end, String::new())
}

/// `<` → `=` (the operator opens the `superclass` wrapper).
fn superclass_edit(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    let superclass = node.child_by_field_name("superclass")?;
    let tokens = anonymous_tokens(source, superclass, b"<");
    let lt = tokens.first()?;
    Some((lt.start_byte(), lt.end_byte(), "=".into()))
}

/// Drop the struct block's own `end`; the class `end` closes the block.
fn block_end_edit(source: &SourceFile, parent: Node<'_>) -> Option<(usize, usize, String)> {
    let tokens = anonymous_tokens(source, parent, b"end");
    let end = tokens.last()?;
    let (lo, hi) = hspace_span(source, end.start_byte(), end.end_byte());
    Some((lo, hi, String::new()))
}

/// Empty class body: remove the trailing `end` (or the rest of the line).
fn empty_body_edit(
    source: &SourceFile,
    node: Node<'_>,
    parent: Node<'_>,
) -> Option<(usize, usize, String)> {
    let tokens = anonymous_tokens(source, node, b"end");
    let class_end = tokens.last()?;
    let (class_first, _) = source.offset_to_line_col(class_end.start_byte());
    let (node_first, _) = source.offset_to_line_col(node.start_byte());
    if class_first == node_first {
        // Single-line: remove everything after the struct call.
        Some((parent.end_byte(), node.end_byte(), String::new()))
    } else {
        let (start, stop) = line_bounds(source, class_end.start_byte());
        Some((start, stop, String::new()))
    }
}

/// Corrections turning `class X < Struct.new(…)` into `X = Struct.new(…)`.
pub(super) fn struct_corrections(
    source: &SourceFile,
    node: Node<'_>,
    parent: Node<'_>,
    is_block: bool,
) -> Vec<(usize, usize, String)> {
    let mut edits = vec![keyword_edit(source, node, source.as_bytes())];
    if let Some(edit) = superclass_edit(source, node) {
        edits.push(edit);
    }
    if is_block {
        if let Some(edit) = block_end_edit(source, parent) {
            edits.push(edit);
        }
    } else if node.child_by_field_name("body").is_none() {
        // Empty class body.
        if let Some(edit) = empty_body_edit(source, node, parent) {
            edits.push(edit);
        }
    } else {
        edits.push((parent.end_byte(), parent.end_byte(), " do".into()));
    }
    edits
}

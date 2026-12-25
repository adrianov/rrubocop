//! Correction edits for Rails/WhereMissing.

use tree_sitter::Node;

use super::search::{condition_pairs, missing_relationship_pair};
use crate::cop::shared::{argument_nodes, method_node, node_bytes};
use crate::parse::source::SourceFile;

fn line_of(bytes: &[u8], pos: usize) -> usize {
    bytes[..pos].iter().filter(|b| **b == b'\n').count()
}

fn same_line(source: &SourceFile, a: usize, b: usize) -> bool {
    let bytes = source.as_bytes();
    line_of(bytes, a) == line_of(bytes, b)
}

/// Beginning of the line through `start`, past the newline after `end`
/// (`range_by_whole_lines(range, include_final_newline: true)`).
fn whole_line_range(source: &SourceFile, start: usize, end: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let line_start = bytes[..start].iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    let line_end = bytes[end..]
        .iter()
        .position(|b| *b == b'\n')
        .map_or(bytes.len(), |i| end + i + 1);
    (line_start, line_end)
}

/// The `.` / `&.` connecting a receiver to this call's method.
fn dot_span(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
        .map(|d| (d.start_byte(), d.end_byte()))
}

fn select_start(node: Node<'_>) -> usize {
    method_node(node).map(|m| m.start_byte()).unwrap_or(node.start_byte())
}

fn spans_lines(source: &SourceFile, node: Node<'_>) -> bool {
    let bytes = source.as_bytes();
    line_of(bytes, node.start_byte()) != line_of(bytes, node.end_byte())
}

/// The pair plus one adjacent separator (right sibling, else left sibling).
fn removal_range(pairs: &[Node<'_>], idx: usize) -> (usize, usize) {
    if let Some(right) = pairs.get(idx + 1) {
        return (pairs[idx].start_byte(), right.start_byte());
    }
    if idx > 0 {
        return (pairs[idx - 1].end_byte(), pairs[idx].end_byte());
    }
    (pairs[idx].start_byte(), pairs[idx].end_byte())
}

/// Edit removing the matching pair when the `where` hash has extra
/// conditions (`replace_range`: pair + one adjacent separator).
fn pair_removal(
    source: &SourceFile,
    where_node: Node<'_>,
    hash_arg: Node<'_>,
) -> Option<(usize, usize)> {
    let pairs = condition_pairs(source, where_node, hash_arg);
    let idx = pairs.iter().position(|p| missing_relationship_pair(source, *p))?;
    Some(removal_range(&pairs, idx))
}

/// Edits removing the chained `.where(authors: { id: nil })` call.
fn where_removal(
    source: &SourceFile,
    left_joins: Node<'_>,
    where_node: Node<'_>,
) -> Vec<(usize, usize)> {
    let where_sel = select_start(where_node);
    let where_end = where_node.end_byte();
    if spans_lines(source, left_joins)
        && !same_line(source, select_start(left_joins), where_sel)
    {
        let (ls, le) = whole_line_range(source, where_sel, where_end);
        return vec![(ls, le)];
    }
    let mut edits = Vec::new();
    let dot_holder = if where_node.child_by_field_name("receiver").is_some() {
        where_node
    } else {
        left_joins
    };
    edits.extend(dot_span(source, dot_holder));
    edits.push((where_sel, where_end));
    edits
}

/// All replacement ranges for the `where` side of the offense.
pub(crate) fn edits(
    source: &SourceFile,
    left_joins: Node<'_>,
    where_node: Node<'_>,
) -> Vec<(usize, usize)> {
    let Some(hash_arg) = argument_nodes(where_node).first().map(|n| *n) else {
        return Vec::new();
    };
    let multi = condition_pairs(source, where_node, hash_arg).len() > 1;
    if multi {
        pair_removal(source, where_node, hash_arg).into_iter().collect()
    } else {
        where_removal(source, left_joins, where_node)
    }
}

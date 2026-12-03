//! Duplicate-line reporting helpers for group scanners.

use tree_sitter::Node;

use crate::cop::shared::method_node;
use crate::parse::source::SourceFile;

pub fn stmt_line(source: &SourceFile, stmt: Node<'_>) -> usize {
    source.offset_to_line_col(stmt.start_byte()).0
}

pub fn method_loc(source: &SourceFile, stmt: Node<'_>) -> (usize, usize) {
    let target = method_node(stmt).unwrap_or(stmt);
    source.offset_to_line_col(target.start_byte())
}

pub fn other_lines(lines: &[usize], skip: usize) -> Vec<String> {
    lines
        .iter()
        .filter(|l| **l != skip)
        .map(|l| l.to_string())
        .collect()
}

pub fn earliest_line(lines: &[usize]) -> usize {
    lines.iter().copied().min().unwrap_or(0)
}

pub fn metadata_symbols_key(source: &SourceFile, symbols: &[tree_sitter::Node<'_>]) -> String {
    use crate::cop::shared::node_bytes;
    symbols
        .iter()
        .map(|s| format!("{:?}", node_bytes(source, *s)))
        .collect::<Vec<_>>()
        .join(",")
}
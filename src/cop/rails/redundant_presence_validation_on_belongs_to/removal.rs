//! Removal/insertion edit ranges for presence-validation cleanup.

use tree_sitter::Node;

use super::super::util::Hit;
use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

fn hspace_end(source: &SourceFile, mut pos: usize) -> usize {
    let bytes = source.as_bytes();
    while pos < bytes.len() && (bytes[pos] == b' ' || bytes[pos] == b'\t') {
        pos += 1;
    }
    pos
}

fn hspace_start(source: &SourceFile, mut pos: usize) -> usize {
    let bytes = source.as_bytes();
    while pos > 0 && (bytes[pos - 1] == b' ' || bytes[pos - 1] == b'\t') {
        pos -= 1;
    }
    pos
}

/// `key, ` to the right of a removed key symbol.
fn key_removal_range(source: &SourceFile, key: Node<'_>) -> (usize, usize) {
    let mut end = hspace_end(source, key.end_byte());
    let bytes = source.as_bytes();
    if end < bytes.len() && bytes[end] == b',' {
        end = hspace_end(source, end + 1);
    }
    (key.start_byte(), end)
}

/// `, presence: true` to the left of a removed option pair.
fn pair_removal_range(source: &SourceFile, pair: Node<'_>) -> (usize, usize) {
    let mut start = hspace_start(source, pair.start_byte());
    let bytes = source.as_bytes();
    if start > 0 && bytes[start - 1] == b',' {
        start = hspace_start(source, start - 1);
    }
    (start, pair.end_byte())
}

/// `range_by_whole_lines(node, include_final_newline: true)`.
fn whole_lines_range(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let (start_line, _) = source.offset_to_line_col(node.start_byte());
    let (end_line, _) = source.offset_to_line_col(node.end_byte());
    let start = source.line_start(start_line).unwrap_or(node.start_byte());
    let end = source
        .line_start(end_line + 1)
        .unwrap_or(source.as_bytes().len());
    (start, end)
}

/// Remove the whole `validates` line or just the matched keys.
fn single_pair_edits(
    source: &SourceFile,
    hit: &mut Hit,
    node: Node<'_>,
    keys: &[(&str, Node<'_>)],
    matched: &[&str],
    matched_nodes: &[Node<'_>],
) {
    if matched.len() == keys.len() {
        let (start, end) = whole_lines_range(source, node);
        hit.edits.push((start, end, String::new()));
        return;
    }
    for key in matched_nodes {
        let (start, end) = key_removal_range(source, *key);
        hit.edits.push((start, end, String::new()));
    }
}

/// Other option-pair texts (everything but the presence pair).
fn other_option_texts(source: &SourceFile, pairs: &[Node<'_>], presence: Node<'_>) -> Vec<String> {
    pairs
        .iter()
        .filter(|p| **p != presence)
        .map(|p| node_text(source, *p))
        .collect()
}

/// Inserted `validates :k1, :k2, <other options>` text.
fn split_validates_text(
    source: &SourceFile,
    node: Node<'_>,
    pairs: &[Node<'_>],
    presence: Node<'_>,
    matched: &[&str],
) -> String {
    let (_, column) = source.offset_to_line_col(node.start_byte());
    let indent = " ".repeat(column);
    let others = other_option_texts(source, pairs, presence);
    let keys = matched
        .iter()
        .map(|k| format!(":{k}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{indent}validates {keys}, {}\n", others.join(", "))
}

/// Insertion point: line start after the original `validates`.
fn next_line_start(source: &SourceFile, node: Node<'_>) -> usize {
    let (_, end_line) = source.offset_to_line_col(node.end_byte());
    source
        .line_start(end_line + 1)
        .unwrap_or(source.as_bytes().len())
}

/// Extract a separate `validates` for the association keys, then remove them.
fn split_validates_edits(
    source: &SourceFile,
    hit: &mut Hit,
    node: Node<'_>,
    pairs: &[Node<'_>],
    presence: Node<'_>,
    matched: &[&str],
    matched_nodes: &[Node<'_>],
) {
    let inserted = split_validates_text(source, node, pairs, presence, matched);
    let at = next_line_start(source, node);
    hit.edits.push((at, at, inserted));
    for key in matched_nodes {
        let (start, end) = key_removal_range(source, *key);
        hit.edits.push((start, end, String::new()));
    }
}

/// Append the autocorrect edits for the matched association keys.
pub(super) fn push_edits(
    source: &SourceFile,
    hit: &mut Hit,
    node: Node<'_>,
    keys: &[(&str, Node<'_>)],
    matched: &[&str],
    pairs: &[Node<'_>],
    presence: Node<'_>,
) {
    let matched_nodes: Vec<Node<'_>> = keys
        .iter()
        .filter(|(k, _)| matched.contains(k))
        .map(|(_, n)| *n)
        .collect();
    if pairs.len() == 1 {
        single_pair_edits(source, hit, node, keys, matched, &matched_nodes);
    } else if matched.len() == keys.len() {
        let (start, end) = pair_removal_range(source, presence);
        hit.edits.push((start, end, String::new()));
    } else {
        split_validates_edits(source, hit, node, pairs, presence, matched, &matched_nodes);
    }
}

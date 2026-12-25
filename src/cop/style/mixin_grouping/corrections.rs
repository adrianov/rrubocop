//! Text-edit builders for Style/MixinGrouping corrections.

use tree_sitter::Node;

use super::args_of;
use crate::cop::shared::call_method_name;
use crate::parse::source::SourceFile;

pub(super) fn indent_of(source: &SourceFile, node: Node<'_>) -> String {
    let bytes = source.as_bytes();
    let line_start = bytes[..node.start_byte()]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    String::from_utf8_lossy(&bytes[line_start..node.start_byte()])
        .trim_end()
        .to_string()
}

pub(super) fn node_text_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

/// Split `include Bar, Qux` into reversed per-line statements (reference order).
pub(super) fn separate(source: &SourceFile, node: Node<'_>) -> String {
    let method = mixin_name(source, node);
    let indent = indent_of(source, node);
    let args: Vec<String> = args_of(node).iter().rev().map(|a| node_text_of(source, *a)).collect();
    let mut lines = vec![format!("{method} {}", args[0])];
    for arg in &args[1..] {
        lines.push(format!("{indent}{method} {arg}"));
    }
    lines.join("\n")
}

/// Grouped correction on the first member: reverse the group's arguments.
pub(super) fn group_into(source: &SourceFile, node: Node<'_>, members: &[Node<'_>]) -> String {
    let names: Vec<String> = members
        .iter()
        .rev()
        .flat_map(|m| args_of(*m))
        .map(|a| node_text_of(source, a))
        .collect();
    format!("{} {}", mixin_name(source, node), names.join(", "))
}

/// Removal range of a subsequent grouped mixin, consuming blank separation.
pub(super) fn removal_range(source: &SourceFile, node: Node<'_>, prev_end: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let between = &bytes[prev_end..node.start_byte()];
    if between.iter().all(|&b| b.is_ascii_whitespace()) {
        return (prev_end, node.end_byte());
    }
    (node.start_byte(), node.end_byte())
}

pub(super) fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

fn mixin_name(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(call_method_name(source, node).unwrap_or(b"include")).into_owned()
}

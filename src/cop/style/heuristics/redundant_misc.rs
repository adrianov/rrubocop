//! Heuristic matchers for breadth-first Style cops.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

pub fn matches_redundant_capital_w(
    source: &SourceFile,
    node: Node<'_>,
    _config: &CopConfig,
) -> bool {
    if node.kind() != "string_array" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    b.starts_with(b"%W")
}

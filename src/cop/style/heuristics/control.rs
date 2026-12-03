//! Heuristic matchers for breadth-first Style cops.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

#[allow(dead_code)]
pub fn matches_if_with_semicolon(source: &SourceFile, node: Node<'_>, _config: &CopConfig) -> bool {
    if node.kind() != "if" && node.kind() != "unless" {
        return false;
    }
    // `if cond; body` — then child starts with ;
    let mut cur = node.walk();
    let Some(then_n) = node.children(&mut cur).find(|ch| ch.kind() == "then") else {
        return false;
    };
    let b = &source.as_bytes()[then_n.start_byte()..then_n.end_byte()];
    b.starts_with(b";")
}

#[allow(dead_code)]
pub fn matches_one_line_conditional(
    _source: &SourceFile,
    node: Node<'_>,
    _config: &CopConfig,
) -> bool {
    if !matches!(node.kind(), "if" | "unless") {
        return false;
    }
    if node.start_position().row != node.end_position().row {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur).any(|ch| ch.kind() == "else")
}

//! Heuristic matchers for breadth-first Style cops.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

#[allow(dead_code)]
pub fn matches_bare_percent_literals(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    percent_style_mismatch(b, config.get_str("EnforcedStyle", "bare_percent"))
}

#[allow(dead_code)]
fn percent_style_mismatch(b: &[u8], style: &str) -> bool {
    let is_bare = is_bare_percent(b);
    // RuboCop only treats `%Q` as the opposite of bare `%()` — not `%q`.
    match style {
        "bare_percent" => b.starts_with(b"%Q"),
        "percent_q" => is_bare,
        _ => false,
    }
}

#[allow(dead_code)]
fn is_bare_percent(b: &[u8]) -> bool {
    b.starts_with(b"%(")
        || b.starts_with(b"%[")
        || b.starts_with(b"%{")
        || b.starts_with(b"%<")
        || (b.len() >= 2 && b[0] == b'%' && !b[1].is_ascii_alphabetic())
}

#[allow(dead_code)]
pub fn matches_command_literal(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    let is_pct = b.starts_with(b"%x");
    let is_bt = b.starts_with(b"`");
    if !is_pct && !is_bt {
        return false;
    }
    match config.get_str("EnforcedStyle", "backticks") {
        "backticks" => is_pct,
        "percent_x" => is_bt,
        "mixed" => false,
        _ => false,
    }
}

#[allow(dead_code)]
pub fn matches_percent_q_literals(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    match config.get_str("EnforcedStyle", "lower_case_q") {
        "lower_case_q" => b.starts_with(b"%Q"),
        "upper_case_q" => b.starts_with(b"%q"),
        _ => false,
    }
}

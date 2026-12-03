//! Source rewrite for RedundantMerge: assignment lines, or an `if` block for modifiers.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

const MODIFIERS: &[&str] = &["if_modifier", "unless_modifier", "while_modifier", "until_modifier"];

fn line_indent_text(source: &SourceFile, node: Node<'_>) -> String {
    let line = source.offset_to_line_col(node.start_byte()).0;
    let blanks = |c: &char| c.is_whitespace();
    source.line_text(line).unwrap_or_default().chars().take_while(blanks).collect()
}

/// `if cond ... end` form of a modifier statement with several assignments.
fn block_form(source: &SourceFile, parent: Node<'_>, lead: &str, lines: &[String], width: usize) -> String {
    let indent = " ".repeat(width);
    let body = lines.join(&format!("\n{indent}{lead}"));
    let keyword = parent.child(1).map(|k| node_text(source, k)).unwrap_or_default();
    let cond = parent.child_by_field_name("condition").map(|c| node_text(source, c)).unwrap_or_default();
    format!("{keyword} {cond}\n{lead}{indent}{body}\n{lead}end")
}

/// Replacement for the whole `merge!` call (or its modifier parent).
pub fn rewrite<'a>(source: &SourceFile, node: Node<'a>, lines: &[String], width: usize) -> (Node<'a>, String) {
    let lead = line_indent_text(source, node);
    let parent = node.parent().filter(|p| MODIFIERS.contains(&p.kind()) && lines.len() > 1);
    match parent {
        Some(parent) => (parent, block_form(source, parent, &lead, lines, width)),
        None => (node, lines.join(&format!("\n{lead}"))),
    }
}

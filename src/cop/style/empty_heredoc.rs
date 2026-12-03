//! Style/EmptyHeredoc — empty heredoc → empty string literal.

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyHeredoc;

const MSG: &str = "Use an empty string literal instead of heredoc.";

impl Cop for EmptyHeredoc {
    fn name(&self) -> &'static str {
        "Style/EmptyHeredoc"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["heredoc_beginning"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if is_xstr_heredoc(source, node) {
            return;
        }
        let Some(body) = following_heredoc_body(node) else {
            return;
        };
        if !empty_heredoc_content(source, body) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if let Some(end) = heredoc_end_node(body) {
            if push_replace(
                &mut corrections,
                node.start_byte(),
                end.end_byte(),
                "''",
                self.name(),
            ) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

fn is_xstr_heredoc(source: &SourceFile, beginning: Node<'_>) -> bool {
    let bytes = &source.as_bytes()[beginning.start_byte()..beginning.end_byte()];
    bytes.contains(&b'`')
}

fn following_heredoc_body(beginning: Node<'_>) -> Option<Node<'_>> {
    let parent = beginning.parent()?;
    let mut cur = parent.walk();
    let mut seen = false;
    for child in parent.children(&mut cur) {
        if seen && child.kind() == "heredoc_body" {
            return Some(child);
        }
        if child.id() == beginning.id() {
            seen = true;
        }
    }
    None
}

fn empty_heredoc_content(source: &SourceFile, body: Node<'_>) -> bool {
    let mut cur = body.walk();
    let Some(content) = body.children(&mut cur).find(|c| c.kind() == "heredoc_content") else {
        return true;
    };
    let b = &source.as_bytes()[content.start_byte()..content.end_byte()];
    b.is_empty() || b == b"\n"
}

fn heredoc_end_node(body: Node<'_>) -> Option<Node<'_>> {
    let mut cur = body.walk();
    body.children(&mut cur).find(|c| c.kind() == "heredoc_end")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyHeredoc, "cops/style/empty_heredoc");
}

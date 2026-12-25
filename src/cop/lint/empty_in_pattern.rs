//! Lint/EmptyInPattern — `in` pattern branches without a body.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/empty_in_pattern.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/EmptyInPattern.
pub struct EmptyInPattern;

const MSG: &str = "Avoid `in` branches without a body.";

fn span_has_comment(node: Node<'_>) -> bool {
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut stack = vec![tree_root(node)];
    while let Some(n) = stack.pop() {
        if comment_overlaps(n, start, end) {
            return true;
        }
        if outside_span(n, start, end) {
            continue;
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    false
}

fn tree_root(node: Node<'_>) -> Node<'_> {
    let mut root = node;
    while let Some(p) = root.parent() {
        root = p;
    }
    root
}

fn comment_overlaps(n: Node<'_>, start: usize, end: usize) -> bool {
    n.kind() == "comment" && n.start_byte() < end && n.end_byte() > start
}

fn outside_span(n: Node<'_>, start: usize, end: usize) -> bool {
    n.end_byte() < start || n.start_byte() > end
}

impl Cop for EmptyInPattern {
    fn name(&self) -> &'static str {
        "Lint/EmptyInPattern"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["case_match"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let allow_comments = config.get_bool("AllowComments", true);
        let mut cur = node.walk();
        for clause in node
            .named_children(&mut cur)
            .filter(|c| c.kind() == "in_clause")
        {
            if clause.child_by_field_name("body").is_some() {
                continue;
            }
            if allow_comments && span_has_comment(clause) {
                continue;
            }
            let (line, col) = source.offset_to_line_col(clause.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyInPattern, "cops/lint/empty_in_pattern");
}

//! Lint/EmptyWhen — `when` branches without a body.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/empty_when.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/EmptyWhen.
pub struct EmptyWhen;

const MSG: &str = "Avoid `when` branches without a body.";

fn root_of(node: Node<'_>) -> Node<'_> {
    let mut root = node;
    while let Some(p) = root.parent() {
        root = p;
    }
    root
}

fn comment_hit(n: Node<'_>, start: usize, end: usize) -> bool {
    n.kind() == "comment" && n.start_byte() < end && n.end_byte() > start
}

fn descend_within<'a>(n: Node<'a>, start: usize, end: usize, stack: &mut Vec<Node<'a>>) {
    if n.end_byte() < start || n.start_byte() > end {
        return;
    }
    let mut cur = n.walk();
    for child in n.children(&mut cur) {
        stack.push(child);
    }
}

fn span_has_comment(node: Node<'_>) -> bool {
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut stack = vec![root_of(node)];
    while let Some(n) = stack.pop() {
        if comment_hit(n, start, end) {
            return true;
        }
        descend_within(n, start, end, &mut stack);
    }
    false
}

impl Cop for EmptyWhen {
    fn name(&self) -> &'static str {
        "Lint/EmptyWhen"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["case"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !node.is_named() {
            return;
        }
        let allow_comments = config.get_bool("AllowComments", true);
        let mut cur = node.walk();
        for clause in node.named_children(&mut cur).filter(|c| c.kind() == "when") {
            report_clause(self, source, clause, allow_comments, diagnostics);
        }
    }
}

fn report_clause(
    cop: &EmptyWhen,
    source: &SourceFile,
    clause: Node<'_>,
    allow_comments: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if clause.child_by_field_name("body").is_some() {
        return;
    }
    if allow_comments && span_has_comment(clause) {
        return;
    }
    let (line, col) = source.offset_to_line_col(clause.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyWhen, "cops/lint/empty_when");
}

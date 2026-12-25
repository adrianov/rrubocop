//! Lint/EmptyConditionalBody — `if` / `elsif` / `unless` branches without a body.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/empty_conditional_body.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/EmptyConditionalBody.
pub struct EmptyConditionalBody;

const MSG: &str = "Avoid `{}` branches without a body.";

fn keyword(node: Node<'_>) -> &'static str {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if !child.is_named() {
            match child.kind() {
                "if" | "unless" | "elsif" => return child.kind(),
                _ => {}
            }
        }
    }
    "if"
}

fn end_keyword_line(node: Node<'_>) -> Option<usize> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| !c.is_named() && c.kind() == "end")
        .last()
        .map(|c| c.start_position().row)
}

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

impl Cop for EmptyConditionalBody {
    fn name(&self) -> &'static str {
        "Lint/EmptyConditionalBody"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "elsif"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !node.is_named() || skip_clause(node) {
            return;
        }
        if config.get_bool("AllowComments", true) && span_has_comment(node) {
            return;
        }
        let kw = keyword(node);
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.replace("{}", kw)));
    }
}

/// Bodyless or one-line form (`if c then end`), handled elsewhere.
fn skip_clause(node: Node<'_>) -> bool {
    if node.child_by_field_name("consequence").is_some() {
        return true;
    }
    let if_row = node.start_position().row;
    end_keyword_line(node) == Some(if_row)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyConditionalBody, "cops/lint/empty_conditional_body");
}

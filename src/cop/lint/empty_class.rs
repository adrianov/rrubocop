//! Lint/EmptyClass — classes and metaclasses without a body.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/empty_class.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/EmptyClass.
pub struct EmptyClass;

const CLASS_MSG: &str = "Empty class detected.";
const METACLASS_MSG: &str = "Empty metaclass detected.";

/// Comment node overlapping the node span.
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

fn span_has_comment(source: &SourceFile, node: Node<'_>) -> bool {
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut stack = vec![root_of(node)];
    while let Some(n) = stack.pop() {
        if comment_hit(n, start, end) {
            return true;
        }
        descend_within(n, start, end, &mut stack);
    }
    let _ = source;
    false
}

impl Cop for EmptyClass {
    fn name(&self) -> &'static str {
        "Lint/EmptyClass"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "singleton_class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !node.is_named() || empty_body(node) {
            return;
        }
        if config.get_bool("AllowComments", false) && span_has_comment(source, node) {
            return;
        }
        let msg = if node.kind() == "class" { CLASS_MSG } else { METACLASS_MSG };
        push_offense(self, source, node, msg, diagnostics);
    }
}

/// Body-less node whose superclass legitimately creates a subclass.
fn empty_body(node: Node<'_>) -> bool {
    if node.child_by_field_name("body").is_some() {
        return true;
    }
    // `class Foo < Bar; end` legitimately creates a subclass.
    node.kind() == "class" && node.child_by_field_name("superclass").is_some()
}

fn push_offense(
    cop: &EmptyClass,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, msg.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyClass, "cops/lint/empty_class");
}

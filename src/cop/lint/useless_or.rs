//! Lint/UselessOr — `||` fallback after a method that always returns truthy.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_or.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_safe_navigation, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UselessOr;

const TRUTHY_RETURN_VALUE_METHODS: [&[u8]; 14] = [
    b"to_a", b"to_c", b"to_d", b"to_i", b"to_f", b"to_h", b"to_r", b"to_s", b"to_sym", b"intern",
    b"inspect", b"hash", b"object_id", b"__id__",
];

fn is_or_operator(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && matches!(node_bytes_kind(source, c), b"||" | b"or"))
}

fn node_bytes_kind<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// `(send _ %TRUTHY_RETURN_VALUE_METHODS)` — method call (not `&.`) whose
/// method is in the set. A bare name (`to_s || x`) is RuboCop's
/// `(send nil :to_s)`, i.e. also matched.
fn truthy_return_value_method(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "call" => {
            !call_safe_navigation(node)
                && call_method_name(source, node)
                    .is_some_and(|m| TRUTHY_RETURN_VALUE_METHODS.contains(&m))
        }
        "identifier" => {
            let name = node_bytes_kind(source, node);
            TRUTHY_RETURN_VALUE_METHODS.contains(&name)
        }
        _ => false,
    }
}

fn operands(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    Some((
        node.child_by_field_name("left")?,
        node.child_by_field_name("right")?,
    ))
}

/// Parenthesized operands (`(a || b)`) and `begin` blocks hide the or-node
/// from its real parent; climb one level like RuboCop's `begin_type?` check.
fn climb_parens(node: Node<'_>) -> Option<Node<'_>> {
    let parent = node.parent()?;
    if matches!(parent.kind(), "begin" | "parenthesized_statements") {
        parent.parent()
    } else {
        Some(parent)
    }
}

fn offense_span(source: &SourceFile, or_node: Node<'_>) -> (usize, usize) {
    let mut cur = or_node.walk();
    let operator = or_node
        .children(&mut cur)
        .find(|c| !c.is_named() && matches!(node_bytes_kind(source, *c), b"||" | b"or"))
        .unwrap_or(or_node);
    let rhs = or_node.child_by_field_name("right").unwrap_or(or_node);
    (operator.start_byte(), rhs.end_byte())
}

fn first_line_width(source: &SourceFile, start: usize, end: usize) -> usize {
    let span = source.as_bytes().get(start..end).unwrap_or(&[]);
    let first_line = span.split(|&b| b == b'\n').next().unwrap_or(&[]);
    String::from_utf8_lossy(first_line).chars().count()
}

fn report(
    cop: &UselessOr,
    source: &SourceFile,
    or_node: Node<'_>,
    truthy_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (start, end) = offense_span(source, or_node);
    let rhs = or_node.child_by_field_name("right").unwrap_or(or_node);
    let (line, col) = source.offset_to_line_col(start);
    let message = format!(
        "`{}` will never evaluate because `{}` always returns a truthy value.",
        node_text(source, rhs),
        node_text(source, truthy_node),
    );
    let mut diag = cop.diagnostic(source, line, col, message);
    diag.highlight_length = first_line_width(source, start, end);
    diagnostics.push(diag);
}

impl Cop for UselessOr {
    fn name(&self) -> &'static str {
        "Lint/UselessOr"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_or_operator(source, node) {
            return;
        }
        let Some((lhs, rhs)) = operands(node) else {
            return;
        };
        if truthy_return_value_method(source, lhs) {
            report(self, source, node, lhs, diagnostics);
        } else if truthy_return_value_method(source, rhs) {
            if let Some(parent) = climb_parens(node) {
                if parent.kind() == "binary" && is_or_operator(source, parent) {
                    report(self, source, parent, rhs, diagnostics);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UselessOr, "cops/lint/useless_or");
}

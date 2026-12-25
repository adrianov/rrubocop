//! Lint/MultipleComparison — `x < y < z` needs `&&`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/multiple_comparison.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/MultipleComparison.
pub struct MultipleComparison;

const MSG: &str = "Use the `&&` operator to compare multiple values.";

const COMPARISON_OPERATORS: &[&[u8]] = &[b"<", b">", b"<=", b">="];
const SET_OPERATION_OPERATORS: &[&[u8]] = &[b"&", b"|", b"^"];

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
        .unwrap_or_default()
}

fn is_comparison(op: &[u8]) -> bool {
    COMPARISON_OPERATORS.contains(&op)
}

fn is_set_operation(node: Node<'_>, source: &SourceFile) -> bool {
    node.kind() == "binary" && SET_OPERATION_OPERATORS.contains(&&anon_operator(source, node)[..])
}

fn report(
    cop: &MultipleComparison,
    source: &SourceFile,
    node: Node<'_>,
    center: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    let center_text =
        String::from_utf8_lossy(&source.as_bytes()[center.start_byte()..center.end_byte()]);
    let replacement = format!("{} && {}", center_text, center_text);
    if push_replace(
        &mut corrections,
        center.start_byte(),
        center.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for MultipleComparison {
    fn name(&self) -> &'static str {
        "Lint/MultipleComparison"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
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
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((center, _left)) = chain_parts(source, node) else {
            return;
        };
        // Allows multiple comparison using `&`, `|`, and `^` set operation operators,
        // e.g. `x >= y & y < z`.
        if is_set_operation(center, source) {
            return;
        }
        // RuboCop suppresses the duplicate offense the nested left operand
        // produces for `a > b > c > d` chains (same start position).
        let (line, col) = source.offset_to_line_col(node.start_byte());
        if diagnostics
            .last()
            .is_some_and(|d| d.location.line == line && d.location.column == col)
        {
            return;
        }
        report(self, source, node, center, diagnostics, corrections);
    }
}

/// `(center, left)` of `a {op} b {op} c`: a comparison binary whose left
/// operand is itself a comparison binary.
fn chain_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if !is_comparison(&anon_operator(source, node)) {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    if left.kind() != "binary" || !is_comparison(&anon_operator(source, left)) {
        return None;
    }
    let center = left.child_by_field_name("right")?;
    Some((center, left))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultipleComparison, "cops/lint/multiple_comparison");
}

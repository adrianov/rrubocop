use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/AmbiguousOperatorPrecedence — binary expressions mixing precedence
/// levels without parentheses.
pub struct AmbiguousOperatorPrecedence;

const MSG: &str = "Wrap expressions with varying precedence with parentheses to avoid ambiguity.";

/// Ruby operator precedence groups (higher index binds looser).
fn precedence(op: &[u8]) -> Option<usize> {
    match op {
        b"**" => Some(0),
        b"*" | b"/" | b"%" => Some(1),
        b"+" | b"-" => Some(2),
        b"<<" | b">>" => Some(3),
        b"&" => Some(4),
        b"|" | b"^" => Some(5),
        b"&&" => Some(6),
        b"||" => Some(7),
        _ => None,
    }
}

fn operator_bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("operator")
        .map(|op| node_bytes(source, op))
}

fn parenthesize(
    cop: &AmbiguousOperatorPrecedence,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.end_byte(),
            replacement: format!("({})", node_text_lossy(source, node)),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn node_text_lossy(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

impl Cop for AmbiguousOperatorPrecedence {
    fn name(&self) -> &'static str {
        "Lint/AmbiguousOperatorPrecedence"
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
        let Some(op) = operator_bytes(source, node) else {
            return;
        };
        let Some(prec) = precedence(op) else {
            return; // `and` / `or` / comparison ops are never ambiguous candidates
        };
        let Some(parent) = node.parent() else {
            return;
        };
        if parent.kind() != "binary" {
            return; // parenthesized operands get a `parenthesized_statements` parent
        }
        let Some(parent_op) = operator_bytes(source, parent) else {
            return;
        };
        let Some(parent_prec) = precedence(parent_op) else {
            return;
        };
        if parent_prec > prec {
            parenthesize(self, source, node, diagnostics, corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AmbiguousOperatorPrecedence, "cops/lint/ambiguous_operator_precedence");
}

//! Lint/OrAssignmentToConstant — unintended `||=` on constants.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/or_assignment_to_constant.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/OrAssignmentToConstant.
pub struct OrAssignmentToConstant;

const MSG: &str = "Avoid using or-assignment with constants.";

fn anon_operator<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|c| !c.is_named())
}

fn inside_any_def(node: Node<'_>) -> bool {
    let mut ancestor = node.parent();
    while let Some(a) = ancestor {
        if matches!(a.kind(), "method" | "singleton_method") {
            return true;
        }
        ancestor = a.parent();
    }
    false
}

fn report(
    cop: &OrAssignmentToConstant,
    source: &SourceFile,
    operator: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(operator.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    // Corrections are skipped inside method definitions (RuboCop parity).
    let correctable = !inside_any_def(operator);
    if correctable
        && push_replace(
            &mut corrections,
            operator.start_byte(),
            operator.end_byte(),
            "=",
            cop.name(),
        )
    {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for OrAssignmentToConstant {
    fn name(&self) -> &'static str {
        "Lint/OrAssignmentToConstant"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false // Safe: false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["operator_assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(left) = node.child_by_field_name("left") else {
            return;
        };
        if !matches!(left.kind(), "constant" | "scope_resolution") {
            return;
        }
        let Some(operator) = anon_operator(node) else {
            return;
        };
        if node_bytes(source, operator) != b"||=" {
            return;
        }
        report(self, source, operator, diagnostics, corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OrAssignmentToConstant, "cops/lint/or_assignment_to_constant");
}

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/AmbiguousAssignment — mistyped shorthand assignments (`x =- y`).
pub struct AmbiguousAssignment;

/// LHS kinds covered by RuboCop's simple assignment types plus aref/setter
/// assignment (both empirically reported by RuboCop 1.77).
const ASSIGN_TARGET_KINDS: &[&str] = &[
    "identifier",
    "instance_variable",
    "class_variable",
    "global_variable",
    "constant",
    "scope_resolution",
    "element_reference",
    "call",
];

fn replacement_for(op: u8) -> Option<&'static str> {
    match op {
        b'-' => Some("-="),
        b'+' => Some("+="),
        b'*' => Some("*="),
        b'!' => Some("!="),
        _ => None,
    }
}

fn eq_operator_pos(node: Node<'_>) -> Option<usize> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "=")
        .map(|c| c.start_byte())
}

impl Cop for AmbiguousAssignment {
    fn name(&self) -> &'static str {
        "Lint/AmbiguousAssignment"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let lhs = node.child_by_field_name("left").or_else(|| node.named_children(&mut node.walk()).next());
        let Some((eq, op_char)) = lhs.filter(is_assign_target).and_then(|_| suspicious_eq(source, node)) else {
            return;
        };
        let Some(op) = replacement_for(op_char) else {
            return;
        };
        emit(self, source, eq, op, diagnostics, corrections);
    }
}

fn is_assign_target(lhs: &Node<'_>) -> bool {
    ASSIGN_TARGET_KINDS.contains(&lhs.kind())
}

/// `=` offset plus first RHS byte when flush against it (RuboCop
/// `range_between(operator.end_pos - 1, rhs.begin_pos + 1)`).
fn suspicious_eq(source: &SourceFile, node: Node<'_>) -> Option<(usize, u8)> {
    let value = node.child_by_field_name("right")?;
    let eq = eq_operator_pos(node)?;
    (value.start_byte() == eq + 1)
        .then_some(source.as_bytes()[eq + 1])
        .map(|b| (eq, b))
}

fn emit(
    cop: &AmbiguousAssignment,
    source: &SourceFile,
    eq: usize,
    op: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(eq);
    let mut diag = cop
        .diagnostic(source, line, col, format!("Suspicious assignment detected. Did you mean `{op}`?"));
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: eq,
            end: eq + 2,
            replacement: op.to_string(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AmbiguousAssignment, "cops/lint/ambiguous_assignment");
}

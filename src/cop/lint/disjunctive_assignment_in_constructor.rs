use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DisjunctiveAssignmentInConstructor — `@x ||=` inside `initialize`.
pub struct DisjunctiveAssignmentInConstructor;

const MSG: &str = "Unnecessary disjunctive assignment. Use plain assignment.";

impl Cop for DisjunctiveAssignmentInConstructor {
    fn name(&self) -> &'static str {
        "Lint/DisjunctiveAssignmentInConstructor"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        if &source.as_bytes()[name.start_byte()..name.end_byte()] != b"initialize" {
            return;
        }
        let Some(body) = node.child_by_field_name("body") else {
            return;
        };
        let mut cur = body.walk();
        for stmt in body.named_children(&mut cur) {
            let Some(op) = leading_or_asgn(source, stmt) else {
                break; // anything else: future assignments can't be judged
            };
            report(self, source, op, diagnostics, &mut corrections);
        }
    }
}

/// Operator node of a leading `@ivar ||=` statement, else `None`.
fn leading_or_asgn<'a>(source: &'a SourceFile, stmt: Node<'a>) -> Option<Node<'a>> {
    if stmt.kind() != "operator_assignment" {
        return None;
    }
    let lhs = stmt.child_by_field_name("left")?;
    let op = stmt.child_by_field_name("operator")?;
    let bytes = &source.as_bytes()[op.start_byte()..op.end_byte()];
    (lhs.kind() == "instance_variable" && bytes == b"||=").then_some(op)
}

fn report(
    cop: &DisjunctiveAssignmentInConstructor,
    source: &SourceFile,
    op: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(op.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: op.start_byte(),
            end: op.end_byte(),
            replacement: "=".to_string(),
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
    crate::cop_fixture_tests!(
        DisjunctiveAssignmentInConstructor,
        "cops/lint/disjunctive_assignment_in_constructor"
    );
}

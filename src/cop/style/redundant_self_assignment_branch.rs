//! Style/RedundantSelfAssignmentBranch — `x = if cond; x; else; y; end`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_self_assignment_branch.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantSelfAssignmentBranch;

const MSG: &str = "Remove the self-assignment branch.";

const IF_FORMS: &[&str] = &["if", "unless", "conditional"];

/// RuboCop's if_branch/else_branch for the expression. `unless` swaps the
/// branches relative to tree-sitter's field order (parser represents
/// `unless c; A; else; B; end` as `(if c B A)`).
fn rubocop_branches<'a>(node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    match node.kind() {
        "if" => Some((
            node.child_by_field_name("consequence")?,
            node.child_by_field_name("alternative"),
        )),
        "unless" => Some((
            node.child_by_field_name("alternative")?,
            node.child_by_field_name("consequence"),
        )),
        "conditional" => Some((
            node.child_by_field_name("consequence")?,
            node.child_by_field_name("alternative"),
        )),
        _ => None,
    }
}

/// `begin`-like branch with more than one statement.
fn multiple_statements(branch: Option<Node<'_>>) -> bool {
    let Some(branch) = branch else {
        return false;
    };
    if !matches!(branch.kind(), "then" | "else") {
        return false;
    }
    let mut cur = branch.walk();
    branch.named_children(&mut cur).count() > 1
}

fn self_assign<'a>(source: &'a SourceFile, variable: &[u8], branch: Option<Node<'a>>) -> bool {
    branch.is_some_and(|b| node_bytes(source, b) == variable)
}

struct Detection<'a> {
    expression: Node<'a>,
    offense_branch: Node<'a>,
    opposite: Option<Node<'a>>,
    keyword: &'static str,
}

fn detect<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<Detection<'a>> {
    let expression = if_expression(node)?;
    let (if_raw, else_raw) = rubocop_branches(expression)?;
    let variable = assigned_variable(source, node)?;
    let (if_branch, else_branch) = branch_values(if_raw, else_raw)?;
    // `x = unless c; x = a; else; b; end` → `x = a unless c`
    if self_assign(source, variable, Some(if_branch)) {
        Some(Detection {
            expression,
            offense_branch: if_branch,
            opposite: else_branch,
            keyword: "unless",
        })
    } else if self_assign(source, variable, else_branch) {
        Some(Detection {
            expression,
            offense_branch: else_branch?,
            opposite: Some(if_branch),
            keyword: "if",
        })
    } else {
        None
    }
}

fn if_expression<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let expression = node.child_by_field_name("right")?;
    IF_FORMS.contains(&expression.kind()).then_some(expression)
}

/// LHS must be a plain local variable (reference dispatches on_lvasgn only).
fn assigned_variable<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let left = node.child_by_field_name("left")?;
    if left.kind() != "identifier" {
        return None;
    }
    Some(node_bytes(source, left))
}

/// Reject multi-statement branches and `elsif` chains; unwrap the pair.
fn branch_values<'a>(
    if_raw: Node<'a>,
    else_raw: Option<Node<'a>>,
) -> Option<(Node<'a>, Option<Node<'a>>)> {
    if multiple_statements(Some(if_raw)) || multiple_statements(else_raw) {
        return None;
    }
    if else_raw.is_some_and(|b| b.kind() == "elsif") {
        return None;
    }
    let if_branch = unwrap_branch(if_raw);
    let else_branch = else_raw.map(unwrap_branch);
    Some((if_branch, else_branch))
}

/// `then`/`else` clause wrappers hold the branch value when single-statement.
fn unwrap_branch(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        let kids: Vec<_> = node.named_children(&mut cur).collect();
        if let [only] = kids.as_slice() {
            return *only;
        }
    }
    node
}

impl Cop for RedundantSelfAssignmentBranch {
    fn name(&self) -> &'static str {
        "Style/RedundantSelfAssignmentBranch"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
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
        let Some(det) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(det.offense_branch.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length =
            det.offense_branch.end_byte() - det.offense_branch.start_byte();
        if self.replace_expression(corrections, source, &det) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

impl RedundantSelfAssignmentBranch {
    /// Rewrite `x = if c; a; else; x = b; end` as `x = a unless c` etc.
    fn replace_expression(
        &self,
        mut corrections: Option<&mut Vec<Correction>>,
        source: &SourceFile,
        det: &Detection<'_>,
    ) -> bool {
        let assignment_value = det
            .opposite
            .map(|b| node_text(source, b))
            .unwrap_or_else(|| "nil".to_string());
        let condition = node_text(
            source,
            det.expression.child_by_field_name("condition").unwrap(),
        );
        let replacement = format!("{assignment_value} {} {condition}", det.keyword);
        push_replace(
            &mut corrections,
            det.expression.start_byte(),
            det.expression.end_byte(),
            replacement,
            self.name(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantSelfAssignmentBranch,
        "cops/style/redundant_self_assignment_branch"
    );
}

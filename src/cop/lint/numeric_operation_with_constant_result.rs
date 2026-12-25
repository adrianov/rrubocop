//! Lint/NumericOperationWithConstantResult — `x * 0`, `x / x`, `x ** 0`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/numeric_operation_with_constant_result.rb
//!
//! RuboCop's patterns distinguish local-variable reads (`(lvar)`) from bare
//! zero-arity calls (`(send nil?)`). The tree-sitter AST has a single
//! `identifier` kind, so lvar/vcall resolution comes from the shared
//! [`crate::model::FileModel`] (`vcall_sites`).

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::model::FileModel;
use crate::parse::source::SourceFile;

/// Lint/NumericOperationWithConstantResult.
pub struct NumericOperationWithConstantResult;

const MSG: &str = "Numeric operation with a constant result detected.";

struct Operation<'a> {
    anchor: Node<'a>,
    lhs: Option<Node<'a>>,
    operation: Vec<u8>,
    rhs: Option<Node<'a>>,
    /// `x *= 0` op-assignment (rhs may be any bare identifier, parser `lvar`).
    abbreviated: bool,
}

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
        .unwrap_or_default()
}

fn is_send_operation(operation: &[u8]) -> bool {
    matches!(operation, b"*" | b"/" | b"**")
}

fn is_op_assignment(operation: &[u8]) -> bool {
    matches!(operation, b"*=" | b"/=" | b"**=")
}

fn extract<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Operation<'a>> {
    match node.kind() {
        "binary" => binary_operation(source, node),
        "operator_assignment" => op_assign_operation(source, node),
        "call" | "command" | "command_call" => send_operation(source, node),
        _ => None,
    }
}

fn binary_operation<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Operation<'a>> {
    Some(Operation {
        anchor: node,
        lhs: node.child_by_field_name("left"),
        operation: anon_operator(source, node),
        rhs: node.child_by_field_name("right"),
        abbreviated: false,
    })
}

fn op_assign_operation<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Operation<'a>> {
    let operator = anon_operator(source, node);
    if !is_op_assignment(&operator) {
        return None;
    }
    Some(Operation {
        anchor: node,
        lhs: node.child_by_field_name("left"),
        operation: operator,
        rhs: node.child_by_field_name("right"),
        abbreviated: true,
    })
}

fn send_operation<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Operation<'a>> {
    let operation = call_method_name(source, node)?.to_vec();
    if !is_send_operation(&operation) {
        return None;
    }
    Some(Operation {
        anchor: node,
        lhs: call_receiver(node),
        operation,
        rhs: argument_nodes(node).first().copied(),
        abbreviated: false,
    })
}

/// `x *= 0` collapses to `x = 0` on the left-hand-side name.
fn abbreviated_replacement(source: &SourceFile, op: &Operation<'_>, result: u8) -> String {
    let lhs = op
        .lhs
        .map(|l| String::from_utf8_lossy(&node_bytes(source, l).to_vec()).into_owned())
        .unwrap_or_default();
    format!("{lhs} = {result}")
}

/// Integer literal whose value is `expected` (covers `00`, `0_0`, …).
fn int_is(source: &SourceFile, node: Node<'_>, expected: u64) -> bool {
    if !node.kind().contains("integer") {
        return false;
    }
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()])
        .replace('_', "")
        .parse::<u64>()
        .is_ok_and(|v| v == expected)
}

fn report(
    cop: &NumericOperationWithConstantResult,
    source: &SourceFile,
    op: &Operation<'_>,
    result: u8,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(op.anchor.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    let replacement = if op.abbreviated {
        abbreviated_replacement(source, op, result)
    } else {
        result.to_string()
    };
    if push_replace(
        &mut corrections,
        op.anchor.start_byte(),
        op.anchor.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for NumericOperationWithConstantResult {
    fn name(&self) -> &'static str {
        "Lint/NumericOperationWithConstantResult"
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

    fn needs_file_model(&self) -> bool {
        true
    }

    fn check_file_model(
        &self,
        source: &SourceFile,
        file_model: &FileModel<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    check_tree(
        self,
        source,
        file_model,
        file_model.tree.root_node(),
        diagnostics,
        corrections.as_deref_mut(),
    );
}
}

fn is_vcall(model: &FileModel<'_>, node: Node<'_>) -> bool {
    node.kind() == "identifier" && model.vcall_sites.contains(&node.start_byte())
}

fn check_tree(
    cop: &NumericOperationWithConstantResult,
    source: &SourceFile,
    model: &FileModel<'_>,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    if let Some(op) = extract(source, node) {
        check_operation(cop, source, model, &op, diagnostics, corrections.as_deref_mut());
    }
    let mut cur = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cur).collect();
    for child in children {
        check_tree(cop, source, model, child, diagnostics, corrections.as_deref_mut());
    }
}

fn check_operation(
    cop: &NumericOperationWithConstantResult,
    source: &SourceFile,
    model: &FileModel<'_>,
    op: &Operation<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(result) = match_result(source, model, op) else {
        return;
    };
    report(cop, source, op, result, diagnostics, corrections);
}

/// Send-form: lhs must be a bare zero-arity call (vcall), rhs an int or vcall.
/// Op-assignment form: rhs may be any bare identifier or int (parser `lvar`).
fn match_result(
    source: &SourceFile,
    model: &FileModel<'_>,
    op: &Operation<'_>,
) -> Option<u8> {
    let lhs_node = op.lhs?;
    if is_op_assignment(&op.operation) {
        return abbreviated_result(source, op, lhs_node);
    }
    send_form_result(source, model, op, lhs_node)
}

/// Op-assignment rhs is always a bare name or literal (parser `lvar`).
fn abbreviated_result(
    source: &SourceFile,
    op: &Operation<'_>,
    lhs_node: Node<'_>,
) -> Option<u8> {
    let rhs_node = op.rhs?;
    let lhs = node_bytes(source, lhs_node).to_vec();
    let rhs = node_bytes(source, rhs_node).to_vec();
    result_for(&lhs, &op.operation, &rhs, rhs_node, source)
}

/// Send form: lhs must be a bare zero-arity call (vcall); rhs an int or vcall.
fn send_form_result(
    source: &SourceFile,
    model: &FileModel<'_>,
    op: &Operation<'_>,
    lhs_node: Node<'_>,
) -> Option<u8> {
    if !is_vcall(model, lhs_node) {
        return None;
    }
    let rhs_node = op.rhs?;
    if !is_vcall(model, rhs_node) && !rhs_node.kind().contains("integer") {
        return None;
    }
    let lhs = node_bytes(source, lhs_node).to_vec();
    let rhs = node_bytes(source, rhs_node).to_vec();
    result_for(&lhs, &op.operation, &rhs, rhs_node, source)
}

fn result_for(
    lhs: &[u8],
    operation: &[u8],
    rhs: &[u8],
    rhs_node: Node<'_>,
    source: &SourceFile,
) -> Option<u8> {
    let rhs_zero = rhs == b"0" || int_is(source, rhs_node, 0);
    if rhs_zero {
        return match operation {
            b"*" | b"*=" => Some(0),
            b"**" | b"**=" => Some(1),
            _ => None,
        };
    }
    if rhs == lhs && matches!(operation, b"/" | b"/=") {
        return Some(1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        NumericOperationWithConstantResult,
        "cops/lint/numeric_operation_with_constant_result"
    );
}

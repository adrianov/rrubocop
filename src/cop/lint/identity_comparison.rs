//! Lint/IdentityComparison — prefer `equal?` over `==` when comparing `object_id`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/identity_comparison.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/IdentityComparison.
pub struct IdentityComparison;

const MSG_FMT: &str = "Use `{bang}equal?` instead of `{op}` when comparing `object_id`.";

fn object_id_operand<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !is_call_like(node.kind()) || call_method_name(source, node) != Some(b"object_id".as_slice())
    {
        return None;
    }
    call_receiver(node)
}

fn is_call_like(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn report(
    cop: &IdentityComparison,
    source: &SourceFile,
    node: Node<'_>,
    lhs_receiver: Node<'_>,
    rhs_receiver: Node<'_>,
    op: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let bang = if op == b"!=" { "!" } else { "" };
    let message = MSG_FMT
        .replace("{bang}", bang)
        .replace("{op}", &String::from_utf8_lossy(op));
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    let lhs = node_bytes(source, lhs_receiver);
    let rhs = node_bytes(source, rhs_receiver);
    let replacement = format!(
        "{}{}.equal?({})",
        bang,
        String::from_utf8_lossy(lhs),
        String::from_utf8_lossy(rhs)
    );
    if push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for IdentityComparison {
    fn name(&self) -> &'static str {
        "Lint/IdentityComparison"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"==", b"!="]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((op, lhs, rhs)) = operands(source, node) else {
            return;
        };
        if op != b"==" && op != b"!=" {
            return;
        }
        let Some(lhs_receiver) = object_id_operand(source, lhs) else {
            return;
        };
        let Some(rhs_receiver) = object_id_operand(source, rhs) else {
            return;
        };
        report(
            self,
            source,
            node,
            lhs_receiver,
            rhs_receiver,
            &op,
            diagnostics,
            corrections,
        );
    }
}

/// `(operator, lhs, rhs)` of a `==`/`!=` binary or method-call form.
fn operands<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Vec<u8>, Node<'a>, Node<'a>)> {
    match node.kind() {
        "binary" => binary_operands(source, node),
        "call" | "command" | "command_call" => call_operands(source, node),
        _ => None,
    }
}

fn binary_operands<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Vec<u8>, Node<'a>, Node<'a>)> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    Some((anon_operator(source, node)?, left, right))
}

fn call_operands<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Vec<u8>, Node<'a>, Node<'a>)> {
    let receiver = call_receiver(node)?;
    let args = crate::cop::shared::argument_nodes(node);
    let arg = args.first().copied()?;
    Some((call_method_name(source, node)?.to_vec(), receiver, arg))
}

/// Operator text of a `binary` node (its single anonymous child token).
fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IdentityComparison, "cops/lint/identity_comparison");
}

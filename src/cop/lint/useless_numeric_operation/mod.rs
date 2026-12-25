//! Lint/UselessNumericOperation — `x + 0`, `x * 1`, `x += 0` and friends.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_numeric_operation.rb

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod analysis;

use analysis::{abbreviated_operator, binary_operator, int_value, is_lvar, sole_argument};

pub struct UselessNumericOperation;

const MSG: &str = "Do not apply inconsequential numeric operations to variables.";

const OPERATORS: [&[u8]; 5] = [b"+", b"-", b"*", b"/", b"**"];

/// `(call (call nil? $_) $_ (int $_))` — `x + 0` where `x` is a bare name.
/// `binary` nodes cover infix form; explicit-call form is `x.+(0)`.
fn useless_binary<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8], u64)> {
    let left = node.child_by_field_name("left")?;
    if left.kind() != "identifier" || is_lvar(source, left) {
        return None;
    }
    let operation = binary_operator(source, node)?;
    let number = int_value(source, node.child_by_field_name("right")?)?;
    Some((left, operation, number))
}

fn useless_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8], u64)> {
    let operation = call_method_name(source, node)?;
    if !OPERATORS.contains(&operation) {
        return None;
    }
    let receiver = call_receiver(node)?;
    if receiver.kind() != "identifier" || is_lvar(source, receiver) {
        return None;
    }
    if safe_nav_call(node) {
        return None;
    }
    let number = int_value(source, sole_argument(node)?)?;
    Some((receiver, operation, number))
}

/// `x&.+ 0` is a csend for the reference — the matcher never matches it.
fn safe_nav_call(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "&.")
}

fn useless_op_asgn<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], u64)> {
    let left = node.child_by_field_name("left")?;
    if left.kind() != "identifier" {
        return None;
    }
    let operation = abbreviated_operator(source, node)?;
    let number = int_value(source, node.child_by_field_name("right")?)?;
    Some((left, operation, number))
}

/// `+`/`-` with 0, or `*`/`/`/`**` with 1. Abbreviated forms (`+=`, `**=`)
/// compare by their base operator.
fn is_useless(operation: &[u8], number: u64) -> bool {
    let base = operation.strip_suffix(b"=").unwrap_or(operation);
    match number {
        0 => matches!(base, b"+" | b"-"),
        1 => matches!(base, b"*" | b"/" | b"**"),
        _ => false,
    }
}

fn abbreviated(operation: &[u8]) -> bool {
    operation.len() > 1 && operation[operation.len() - 1] == b'='
}

fn emit(
    cop: &UselessNumericOperation,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
    replacement: String,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    let mut corrections = corrections;
    diag.corrected = push_replace(
        &mut corrections,
        node.start_byte(),
        node.end_byte(),
        replacement,
        cop.name(),
    );
    diagnostics.push(diag);
}

impl Cop for UselessNumericOperation {
    fn name(&self) -> &'static str {
        "Lint/UselessNumericOperation"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "operator_assignment"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &OPERATORS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let hit = match node.kind() {
            "binary" => useless_binary(source, node),
            "call" => useless_call(source, node),
            "operator_assignment" => useless_op_asgn(source, node),
            _ => None,
        };
        let Some((name_node, operation, number)) = hit else {
            return;
        };
        if !is_useless(operation, number) {
            return;
        }
        let name = node_bytes(source, name_node);
        let replacement = if abbreviated(operation) {
            format!(
                "{} = {}",
                String::from_utf8_lossy(name),
                String::from_utf8_lossy(name)
            )
        } else {
            String::from_utf8_lossy(name).into_owned()
        };
        emit(self, source, node, diagnostics, corrections, replacement);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        UselessNumericOperation,
        "cops/lint/useless_numeric_operation"
    );

    #[test]
    fn assigned_receiver_is_quiet_in_both_call_forms() {
        // An assignment binds the name, so the reference `(call (call nil? $_)
        // $_ (int $_))` matcher stops matching — infix and explicit call alike.
        crate::testutil::assert_cop_offenses_full(
            &UselessNumericOperation,
            b"x += 0\n^^^^^^ Lint/UselessNumericOperation: Do not apply inconsequential numeric operations to variables.\nx + 0\nx.+(0)\n",
        );
        // Unassigned, the bare name stays a vcall and still offends.
        crate::testutil::assert_cop_offenses_full(
            &UselessNumericOperation,
            b"y.+(0)\n^^^^^^ Lint/UselessNumericOperation: Do not apply inconsequential numeric operations to variables.\n",
        );
    }
}

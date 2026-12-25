//! Lint/FloatComparison — precise `==` / `!=` comparisons of floats.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/float_comparison.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/FloatComparison.
pub struct FloatComparison;

const MSG_EQUALITY: &str = "Avoid equality comparisons of floats as they are unreliable.";
const MSG_INEQUALITY: &str = "Avoid inequality comparisons of floats as they are unreliable.";
const MSG_CASE: &str = "Avoid float literal comparisons in case statements as they are unreliable.";

const FLOAT_RETURNING: &[&[u8]] = &[b"to_f", b"Float", b"fdiv"];
const FLOAT_INSTANCE_METHODS: &[&[u8]] = &[
    b"abs",
    b"magnitude",
    b"modulo",
    b"next_float",
    b"prev_float",
    b"quo",
];
fn numeric_zero(source: &SourceFile, node: Node<'_>) -> bool {
    let text = String::from_utf8_lossy(node_bytes(source, node));
    let trimmed = text.trim_start_matches(['-', '+']);
    match trimmed.parse::<f64>() {
        Ok(v) => v == 0.0,
        Err(_) => false,
    }
}

/// Literal whose comparison is fine: zero numeric or `nil`.
fn literal_safe(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "integer" | "float" => numeric_zero(source, node),
        "nil" => true,
        _ => false,
    }
}

fn precision_positive(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node)
        .first()
        .map(|a| {
            a.kind() == "integer"
                && String::from_utf8_lossy(node_bytes(source, *a))
                    .parse::<i64>()
                    .map(|v| v > 0)
                    .unwrap_or(false)
        })
        .unwrap_or(false)
}

fn float_call(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(meth) = call_method_name(source, node) else {
        return false;
    };
    if FLOAT_RETURNING.contains(&meth) {
        return true;
    }
    let Some(recv) = call_receiver(node) else {
        return false;
    };
    if recv.kind() != "float" {
        return false;
    }
    if FLOAT_INSTANCE_METHODS.contains(&meth) {
        return true;
    }
    match meth {
        b"angle" | b"arg" | b"phase" => {
            let text = String::from_utf8_lossy(node_bytes(source, recv));
            text.parse::<f64>()
                .map(|v| v.is_sign_negative())
                .unwrap_or(false)
        }
        b"ceil" | b"floor" | b"round" | b"truncate" => precision_positive(source, node),
        _ => false,
    }
}

fn is_float(source: &SourceFile, node: Option<Node<'_>>) -> bool {
    let Some(node) = node else {
        return false;
    };
    match node.kind() {
        "float" => true,
        "parenthesized_statements" => is_float(source, node.named_child(0)),
        "binary" => {
            let (left, right) = binary_operands(node);
            is_float(source, left) || is_float(source, right)
        }
        "call" => float_call(source, node),
        _ => false,
    }
}

fn binary_operands(node: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>) {
    (
        node.child_by_field_name("left"),
        node.child_by_field_name("right"),
    )
}

fn binary_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let op = node.child_by_field_name("operator")?;
    Some(node_bytes(source, op))
}

impl Cop for FloatComparison {
    fn name(&self) -> &'static str {
        "Lint/FloatComparison"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "case"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"eql?", b"equal?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        match node.kind() {
            "binary" => check_binary(self, source, node, diagnostics),
            "call" => check_call(self, source, node, diagnostics),
            "case" => check_case(self, source, node, diagnostics),
            _ => {}
        }
    }
}

fn check_binary(
    cop: &FloatComparison,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(op) = binary_operator(source, node) else {
        return;
    };
    if op != b"==" && op != b"!=" {
        return;
    }
    let (left, right) = binary_operands(node);
    if !unsafe_comparison(source, node, left, right) {
        return;
    }
    let msg = if op == b"!=" {
        MSG_INEQUALITY
    } else {
        MSG_EQUALITY
    };
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, msg.to_string()));
}

/// A float-vs-nonsafe-literal comparison worth reporting; `node` backs a
/// missing operand (matching the original literal-safe check).
fn unsafe_comparison(
    source: &SourceFile,
    node: Node<'_>,
    left: Option<Node<'_>>,
    right: Option<Node<'_>>,
) -> bool {
    if literal_safe(source, left.unwrap_or(node)) || literal_safe(source, right.unwrap_or(node)) {
        return false;
    }
    is_float(source, left) || is_float(source, right)
}

fn check_call(
    cop: &FloatComparison,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let args = argument_nodes(node);
    if args.len() != 1 {
        return;
    }
    let rhs = args[0];
    let lhs = call_receiver(node);
    if !unsafe_comparison(source, node, lhs, Some(rhs)) {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG_EQUALITY.to_string()));
}

fn check_case(
    cop: &FloatComparison,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut cur = node.walk();
    for clause in node.named_children(&mut cur).filter(|c| c.kind() == "when") {
        check_when_clause(cop, source, clause, diagnostics);
    }
}

fn check_when_clause(
    cop: &FloatComparison,
    source: &SourceFile,
    clause: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut wcur = clause.walk();
    for pattern in clause
        .named_children(&mut wcur)
        .filter(|c| c.kind() == "pattern")
    {
        check_pattern(cop, source, pattern, diagnostics);
    }
}

fn check_pattern(
    cop: &FloatComparison,
    source: &SourceFile,
    pattern: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut pcur = pattern.walk();
    for cond in pattern.named_children(&mut pcur) {
        if !is_float(source, Some(cond)) || literal_safe(source, cond) {
            continue;
        }
        let (line, col) = source.offset_to_line_col(cond.start_byte());
        diagnostics.push(cop.diagnostic(source, line, col, MSG_CASE.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FloatComparison, "cops/lint/float_comparison");
}

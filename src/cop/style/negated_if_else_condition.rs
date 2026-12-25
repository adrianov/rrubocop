//! Style/NegatedIfElseCondition — invert negated if-else / ternary conditions.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod swaps;

use swaps::{invert_condition_text, swap_branch_corrections};

pub struct NegatedIfElseCondition;

fn has_negation_op(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| {
        let t = node_bytes(source, c);
        t == b"!" || t == b"not"
    })
}

fn double_negation(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "unary"
        && has_negation_op(source, node)
        && node
            .child_by_field_name("operand")
            .is_some_and(|o| o.kind() == "unary" && has_negation_op(source, o))
}

fn unwrap_parens<'a>(_source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut out = node;
    while out.kind() == "parenthesized_statements" {
        out = out.child_by_field_name("body").or_else(|| {
            let mut cur = out.walk();
            out.named_children(&mut cur).next()
        })?;
    }
    Some(out)
}

fn negated_condition(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "unary" => has_negation_op(source, node),
        "binary" => {
            let Some(op) = node.child_by_field_name("operator") else {
                return false;
            };
            matches!(node_bytes(source, op), b"!=" | b"!~")
        }
        _ => false,
    }
}

pub(super) fn direct_else_child(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).find(|c| c.kind() == "else")
}

/// Ternaries need an `alternative` field; if-else needs a literal `else` child
/// (elsif chains are skipped).
fn has_swappable_else(node: Node<'_>) -> bool {
    if node.kind() == "conditional" {
        node.child_by_field_name("alternative").is_some()
    } else {
        direct_else_child(node).is_some()
    }
}
fn swappable_condition<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let cond = unwrap_parens(source, node.child_by_field_name("condition")?)?;
    if double_negation(source, cond) || !negated_condition(source, cond) {
        return None;
    }
    Some(cond)
}

/// Static equivalent of RuboCop's `@corrected_nodes` ancestor tracking:
/// an enclosing if-else with a negated condition gets its branches swapped,
/// so correcting this (nested) node's ranges would overlap that edit.
fn corrected_ancestor(source: &SourceFile, node: Node<'_>) -> bool {
    let mut anc = node.parent();
    while let Some(a) = anc {
        if a.kind() == "if"
            && direct_else_child(a).is_some()
            && a.child_by_field_name("condition")
                .and_then(|c| unwrap_parens(source, c))
                .is_some_and(|c| !double_negation(source, c) && negated_condition(source, c))
        {
            return true;
        }
        anc = a.parent();
    }
    false
}

fn apply_swaps(
    cop_name: &'static str,
    source: &SourceFile,
    node: Node<'_>,
    cond: Node<'_>,
    corr: &mut Vec<Correction>,
    diag: &mut Diagnostic,
) {
    // Nested ifs inside an already-corrected ancestor keep the offense
    // but skip the swap (overlapping byte edits).
    if !corrected_ancestor(source, node) {
        invert_condition_correction(corr, source, cond, cop_name);
        swap_branch_corrections(corr, source, node, cop_name);
        diag.corrected = true;
    }
}

fn invert_condition_correction(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    cond: Node<'_>,
    cop_name: &'static str,
) {
    if let Some(text) = invert_condition_text(source, cond) {
        corr.push(Correction {
            start: cond.start_byte(),
            end: cond.end_byte(),
            replacement: text,
            cop_name,
            cop_index: 0,
        });
    }
}

impl Cop for NegatedIfElseCondition {
    fn name(&self) -> &'static str {
        "Style/NegatedIfElseCondition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !has_swappable_else(node) {
            return;
        }
        let Some(cond) = swappable_condition(source, node) else {
            return;
        };
        let kind = if node.kind() == "conditional" {
            "ternary"
        } else {
            "if-else"
        };
        let msg = format!("Invert the negated condition and swap the {kind} branches.");
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            apply_swaps(self.name(), source, node, cond, corr, &mut diag);
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        NegatedIfElseCondition,
        "cops/style/negated_if_else_condition"
    );
}

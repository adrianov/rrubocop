//! Style/MutableConstant — constants assigned mutable literals need `.freeze`.

use tree_sitter::Node;

mod magic_comments;
mod predicates;

use magic_comments::{frozen_string_literal, shareable_constant_value};
use predicates::{
    immutable_literal, is_const_read, is_string_like, operation_produces_immutable,
    parenthesized_range, splat_operand, wrap_in_parens,
};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MutableConstant;

const MSG: &str = "Freeze mutable objects assigned to constants.";

// ---------------------------------------------------------------------------
// The cop
// ---------------------------------------------------------------------------

fn const_assignment<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "assignment" => {
            let left = node
                .child_by_field_name("left")
                .or_else(|| node.named_child(0))?;
            if !is_const_read(left) {
                return None;
            }
            node.child_by_field_name("right")
        }
        "operator_assignment" => operator_assignment_right(source, node),
        _ => None,
    }
}

/// Right side of `CONST ||= value` when the left side is a constant.
fn operator_assignment_right<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let left = node.child_by_field_name("left")?;
    if !is_const_read(left) {
        return None;
    }
    let op = node.child_by_field_name("operator")?;
    (node_bytes(source, op) == b"||=").then(|| node.child_by_field_name("right"))?
}

fn mutable_literal(_source: &SourceFile, value: Node<'_>, target: f64) -> bool {
    if target >= 3.0 && matches!(value.kind(), "regex" | "range") {
        return false;
    }
    match value.kind() {
        k if is_string_like(k) || matches!(k, "hash" | "array" | "regex" | "range") => true,
        "splat_argument" => true,
        "parenthesized_statements" => target <= 2.7 && parenthesized_range(value),
        _ => false,
    }
}

fn literal_style_offense(source: &SourceFile, value: Node<'_>, target: f64) -> bool {
    if !mutable_literal(source, value, target) {
        return false;
    }
    !frozen_string_literal(source, value, target)
        && !shareable_constant_value(source, value, target)
}

fn strict_style_offense(source: &SourceFile, value: Node<'_>, target: f64) -> bool {
    if immutable_literal(value) || (target >= 3.0 && matches!(value.kind(), "regex" | "range")) {
        return false;
    }
    if operation_produces_immutable(source, value) {
        return false;
    }
    !frozen_string_literal(source, value, target)
        && !shareable_constant_value(source, value, target)
}

fn frozen_correct(source: &SourceFile, value: Node<'_>) -> String {
    format!("{}.freeze", shaped_expr(source, value))
}

/// Expression text with splat/string-array/paren shaping applied.
fn shaped_expr(source: &SourceFile, value: Node<'_>) -> String {
    let expr = node_text(source, value);
    if let Some(splat) = splat_operand(value) {
        let splat_src = node_text(source, splat);
        if parenthesized_range(splat) {
            format!("{splat_src}.to_a")
        } else {
            format!("({splat_src}).to_a")
        }
    } else if value.kind() == "string_array" {
        format!("[{expr}]")
    } else if wrap_in_parens(value) {
        format!("({expr})")
    } else {
        expr
    }
}

fn node_text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

impl Cop for MutableConstant {
    fn name(&self) -> &'static str {
        "Style/MutableConstant"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "operator_assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(value) = const_assignment(source, node) else {
            return;
        };
        let target = config.get_f64("TargetRubyVersion", 2.7);
        let strict = config.get_str("EnforcedStyle", "literals") == "strict";
        let bad = if strict {
            strict_style_offense(source, value, target)
        } else {
            literal_style_offense(source, value, target)
        };
        if bad {
            emit_offense(self, source, value, corrections, diagnostics);
        }
    }
}

fn emit_offense(
    cop: &MutableConstant,
    source: &SourceFile,
    value: Node<'_>,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(value.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: value.start_byte(),
            end: value.end_byte(),
            replacement: frozen_correct(source, value),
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
    crate::cop_fixture_tests!(MutableConstant, "cops/style/mutable_constant");
}

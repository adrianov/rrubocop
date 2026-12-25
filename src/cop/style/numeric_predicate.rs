//! Style/NumericPredicate — numeric predicates vs zero comparisons.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod allowed;

use allowed::{allowed_name, ancestor_allowed};

pub struct NumericPredicate;

const COMPARISON_OPS: [&[u8]; 3] = [b"==", b">", b"<"];

fn operator_bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("operator")
        .map(|op| node_bytes(source, op))
}

fn comparison_of(pred: &[u8]) -> Option<&'static str> {
    match pred {
        b"zero?" => Some("=="),
        b"positive?" => Some(">"),
        b"negative?" => Some("<"),
        _ => None,
    }
}

fn is_gvar(node: Node<'_>) -> bool {
    node.kind() == "global_variable"
}

/// `-0` parses as unary minus over the integer zero (Parser folds it into `(int 0)`).
fn int_zero(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "integer" => node_bytes(source, node) == b"0",
        "unary" => match node.child_by_field_name("operator") {
            Some(op) if node_bytes(source, op) == b"-" => node
                .child_by_field_name("operand")
                .is_some_and(|o| o.kind() == "integer" && node_bytes(source, o) == b"0"),
            _ => false,
        },
        _ => false,
    }
}

/// Replacement source for `numeric` when it needs parentheses (binary ops).
fn numeric_source(source: &SourceFile, node: Node<'_>) -> String {
    let text = node_text(source, node);
    if node.kind() == "binary" && !text.starts_with('(') {
        format!("({text})")
    } else {
        text
    }
}

fn is_negated_parent(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| {
        p.kind() == "unary"
            && p.child_by_field_name("operator")
                .is_some_and(|o| matches!(node_bytes(source, o), b"!" | b"not"))
    })
}

fn check_binary_predicate(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(String, String)> {
    let op = operator_bytes(source, node)?;
    if !COMPARISON_OPS.contains(&op) {
        return None;
    }
    // `positive?`/`negative?` need Ruby 2.3+ (`zero?` is older).
    if op != b"==" && config.get_f64("TargetRubyVersion", 2.7) < 2.3 {
        return None;
    }
    let left = node.child_by_field_name("left");
    let right = node.child_by_field_name("right");
    let (zero_left, numeric) = zero_operand(source, left, right)?;
    let predicate = predicate_for(op, zero_left)?;
    let replacement = format!("{}.{}", numeric_source(source, numeric), predicate);
    Some((node_text(source, node), replacement))
}

fn is_int_zero(source: &SourceFile, side: Option<Node<'_>>) -> bool {
    side.is_some_and(|n| !is_gvar(n) && int_zero(source, n))
}

/// `(zero on the left?, numeric operand)` when exactly one side is a
/// non-gvar integer zero.
fn zero_operand<'a>(
    source: &SourceFile,
    left: Option<Node<'a>>,
    right: Option<Node<'a>>,
) -> Option<(bool, Node<'a>)> {
    let zero_left = is_int_zero(source, left);
    let zero_right = is_int_zero(source, right);
    let numeric = if zero_left {
        right.filter(|r| !is_gvar(*r))
    } else if zero_right {
        left.filter(|l| !is_gvar(*l))
    } else {
        None
    }?;
    Some((zero_left, numeric))
}

/// `foo > 0` → positive? but `0 > foo` → negative? (and vice versa for <)
fn predicate_for(op: &[u8], zero_left: bool) -> Option<&'static str> {
    match (op, zero_left) {
        (b"==", _) => Some("zero?"),
        (b">", false) | (b"<", true) => Some("positive?"),
        (b"<", false) | (b">", true) => Some("negative?"),
        _ => None,
    }
}

fn check_predicate_call(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    comparison_style: bool,
) -> Option<(String, String)> {
    if node.kind() == "binary" {
        return None;
    }
    let recv = call_receiver(node)?;
    let name = call_method_name(source, node)?;
    let cmp = comparison_of(name)?;
    if cmp != "==" && config.get_f64("TargetRubyVersion", 2.7) < 2.3 {
        return None;
    }
    let cmp_text = format!("{} {cmp} 0", node_text(source, recv));
    let replacement = if comparison_style && is_negated_parent(source, node) {
        // `!(foo.zero?)` needs parentheses to keep semantics
        format!("({cmp_text})")
    } else {
        cmp_text
    };
    Some((node_text(source, node), replacement))
}

impl Cop for NumericPredicate {
    fn name(&self) -> &'static str {
        "Style/NumericPredicate"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_exclude(&self) -> &'static [&'static str] {
        &["spec/**/*"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "csend"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"zero?", b"positive?", b"negative?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((current, replacement)) = compute_offense(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg_offense(&replacement, &current));
        if let Some(corr) = corrections.as_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement,
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn msg_offense(replacement: &str, current: &str) -> String {
    format!("Use `{replacement}` instead of `{current}`.")
}

fn compute_offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(String, String)> {
    let comparison_style = config.get_str("EnforcedStyle", "predicate") != "predicate";
    let (current, replacement) = if comparison_style {
        if node.kind() == "binary" {
            return None;
        }
        check_predicate_call(source, node, config, true)?
    } else {
        // predicate style: predicate calls are already the preferred form
        match node.kind() {
            "binary" => check_binary_predicate(source, node, config)?,
            _ => return None,
        }
    };
    let name = offending_call_name(source, node);
    if allowed_name(name, config) || ancestor_allowed(source, node, config) {
        return None;
    }
    Some((current, replacement))
}

/// The call/operator name exemption checks run against (`==`, `zero?`, …).
fn offending_call_name<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    if node.kind() == "binary" {
        node.child_by_field_name("operator")
            .map(|op| node_bytes(source, op))
            .unwrap_or(b"")
    } else {
        call_method_name(source, node).unwrap_or(b"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NumericPredicate, "cops/style/numeric_predicate");
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn comparison_style_flags_predicate_calls() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &NumericPredicate,
            b"foo.zero?\n^^^^^^^^^ Style/NumericPredicate: Use `foo == 0` instead of `foo.zero?`.\n",
            cfg("EnforcedStyle", "comparison".into()),
        );
    }

    #[test]
    fn allowed_methods_exempt() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NumericPredicate,
            b"foo.zero?\n",
            cfg("AllowedMethods", serde_yml::Value::from(vec!["zero?"])),
        );
    }
}

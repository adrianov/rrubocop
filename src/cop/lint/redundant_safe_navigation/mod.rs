//! Lint/RedundantSafeNavigation — `&.` on receivers that are guaranteed non-nil.

mod condition;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, call_safe_navigation, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

use condition::{assume_instance_exists, nil_safe_check, operator_text};

/// Lint/RedundantSafeNavigation.
pub struct RedundantSafeNavigation;

const MSG: &str = "Redundant safe navigation detected, use `.` instead.";
const MSG_LITERAL: &str = "Redundant safe navigation with default literal detected.";

impl Cop for RedundantSafeNavigation {
    fn name(&self) -> &'static str {
        "Lint/RedundantSafeNavigation"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if node.kind() == "call" {
            check_csend(self, source, node, config, diagnostics, &mut corrections);
        } else {
            check_or_default(self, source, node, diagnostics, &mut corrections);
        }
    }
}

fn check_csend(
    cop: &RedundantSafeNavigation,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !call_safe_navigation(node) {
        return;
    }
    if !receiver_is_guaranteed(source, node, config) {
        return;
    }
    emit_dot(cop, source, node, diagnostics, corrections, MSG);
}

fn receiver_is_guaranteed(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    call_receiver(node).is_some_and(|r| assume_instance_exists(source, r))
        || nil_safe_check(source, node, config)
}

/// `foo&.to_h || {}` — conversion methods return defaults on `nil`.
fn check_or_default(
    cop: &RedundantSafeNavigation,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((lhs, dot)) = redundant_default_parts(source, node) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(dot.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG_LITERAL.to_string()));
    push_replace(corrections, dot.start_byte(), dot.end_byte(), ".", cop.name());
    push_replace(corrections, lhs.end_byte(), node.end_byte(), "", cop.name());
}

fn redundant_default_parts<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if operator_text(source, node).as_deref() != Some("||") {
        return None;
    }
    let lhs = node.child_by_field_name("left")?;
    let rhs = node.child_by_field_name("right")?;
    if !call_safe_navigation(lhs) {
        return None;
    }
    let method = call_method_name(source, lhs)?;
    if !default_matches(source, method, rhs) {
        return None;
    }
    Some((lhs, safe_nav_dot(source, lhs)?))
}

fn default_matches(source: &SourceFile, method: &[u8], rhs: Node<'_>) -> bool {
    match method {
        b"to_h" => rhs.kind() == "hash",
        b"to_a" => rhs.kind() == "array",
        b"to_s" => rhs.kind() == "string" && rhs.named_child_count() == 0,
        b"to_i" => zero_literal(source, rhs, b"0", "integer"),
        b"to_f" => zero_literal(source, rhs, b"0.0", "float"),
        _ => false,
    }
}

fn zero_literal(source: &SourceFile, rhs: Node<'_>, bytes: &[u8], kind: &str) -> bool {
    rhs.kind() == kind && node_bytes(source, rhs) == bytes
}

fn safe_nav_dot<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"&.")
}

fn emit_dot(
    cop: &RedundantSafeNavigation,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
    msg: &str,
) {
    let Some(dot) = safe_nav_dot(source, node) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(dot.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, msg.to_string()));
    push_replace(corrections, dot.start_byte(), dot.end_byte(), ".", cop.name());
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantSafeNavigation, "cops/lint/redundant_safe_navigation");

    #[test]
    fn no_offense_variants() {
        let src = b"\
foo&.bar
nil&.foo
SNAKE_CONST&.foo
x = if foo&.bar then 1 end
foo&.respond_to?(:to_a)
foo&.to_h
foo&.to_i || 1
foo&.present?
while x
  foo&.is_a?(String)
  y = 1
end
";
        crate::testutil::assert_cop_no_offenses_full(&RedundantSafeNavigation, src);
    }

    #[test]
    fn allowed_methods_config_gates_condition_context() {
        let mut config = CopConfig::default();
        config.options.insert(
            "AllowedMethods".into(),
            serde_yml::Value::from(vec![serde_yml::Value::from("try")]),
        );
        let src = b"return if foo&.try(:bar)\n";
        // `try` in AllowedMethods makes the `&.` redundant in condition context.
        let with_try = crate::testutil::run_cop_full_with_config(&RedundantSafeNavigation, src, config);
        assert_eq!(with_try.len(), 1);
        // Without it, `foo&.try` stays out of the cop's scope.
        assert!(crate::testutil::run_cop_full(&RedundantSafeNavigation, src).is_empty());
    }
}

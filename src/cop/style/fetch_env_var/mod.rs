//! Style/FetchEnvVar — `ENV.fetch` instead of `ENV[]`.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/fetch_env_var.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod condition;

use condition::{
    allowed_var, env_bracket, fetch_msg, is_comparison, new_code, same_nodes, used_in_condition,
};

pub struct FetchEnvVar;

impl Cop for FetchEnvVar {
    fn name(&self) -> &'static str {
        "Style/FetchEnvVar"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = env_bracket(source, node) else {
            return;
        };
        if allowed_var(source, config, name) || allowable_use(source, node) {
            return;
        }
        report(self, source, node, name, config, corrections, diagnostics);
    }
}

/// Diagnostic + `ENV.fetch` replacement for a flagged `ENV[...]`.
fn report(
    cop: &FetchEnvVar,
    source: &SourceFile,
    node: Node<'_>,
    name: Node<'_>,
    config: &CopConfig,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let default_to_nil = config.get_bool("DefaultToNil", true);
    let key = String::from_utf8_lossy(node_bytes(source, name));
    let msg = fetch_msg(default_to_nil, &key);
    let start = node.start_byte();
    let end = node.end_byte();
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = end - start;
    if push_replace(
        &mut corrections,
        start,
        end,
        new_code(source, name, default_to_nil),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Allowable-use classification for a flagged `ENV[...]` node.
fn allowable_use(source: &SourceFile, node: Node<'_>) -> bool {
    if used_as_flag(source, node) || message_chained_with_dot(source, node) || assigned(node) {
        return true;
    }
    if or_lhs(source, node) {
        return true;
    }
    enclosing_condition(node).is_some_and(|cond| used_if_condition_in_body(source, node, cond))
}

fn used_if_condition_in_body(source: &SourceFile, node: Node<'_>, condition: Node<'_>) -> bool {
    if same_nodes(source, condition, node) {
        return true;
    }
    used_in_condition(source, node, condition)
}

/// Nearest `if`-like ancestor's condition, if any.
fn enclosing_condition<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(
            parent.kind(),
            "if" | "unless" | "if_modifier" | "unless_modifier"
        ) {
            return parent.child_by_field_name("condition");
        }
        cur = parent;
    }
    None
}

fn used_as_flag(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if parent.kind() == "unary" {
        return true;
    }
    is_comparison(source, parent)
}

fn message_chained_with_dot(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let recv_is_node = parent
        .child_by_field_name("receiver")
        .is_some_and(|r| r.id() == node.id());
    if !recv_is_node {
        return false;
    }
    parent
        .child_by_field_name("operator")
        .map(|op| node_bytes(source, op) == b"." || node_bytes(source, op) == b"&.")
        .unwrap_or(false)
}

fn assigned(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !matches!(parent.kind(), "assignment" | "operator_assignment") {
        return false;
    }
    parent
        .child_by_field_name("left")
        .is_some_and(|l| l.id() == node.id())
}

/// Parent chain treating `or` and `||` binaries uniformly.
fn or_parent_kind(source: &SourceFile, parent: Node<'_>) -> bool {
    parent.kind() == "or"
        || (parent.kind() == "binary"
            && parent
                .child_by_field_name("operator")
                .is_some_and(|op| node_bytes(source, op) == b"||"))
}

fn or_lhs(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if !or_parent_kind(source, parent) {
        return false;
    }
    let lhs_is_node = parent
        .child_by_field_name("left")
        .is_some_and(|l| l.id() == node.id());
    let parent_is_or = parent.parent().is_some_and(|pp| or_parent_kind(source, pp));
    lhs_is_node || parent_is_or
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FetchEnvVar, "cops/style/fetch_env_var");

    fn config(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(key.into(), value);
        cfg
    }

    #[test]
    fn default_to_nil_false_message() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FetchEnvVar,
            b"ENV['X']\n^^^^^^^^ Style/FetchEnvVar: Use `ENV.fetch('X')` instead of `ENV['X']`.\n",
            config("DefaultToNil", serde_yml::Value::from(false)),
        );
    }

    #[test]
    fn allowed_vars_skipped() {
        let cfg = config(
            "AllowedVars",
            serde_yml::Value::from(vec!["ALLOWED".to_string()]),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FetchEnvVar,
            b"ENV['ALLOWED']\n",
            cfg,
        );
    }
}

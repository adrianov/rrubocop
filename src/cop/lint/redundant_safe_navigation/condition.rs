//! Receiver-nilability analysis for `Lint/RedundantSafeNavigation`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, is_screaming_snake_case, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) const DEFAULT_ALLOWED_METHODS: &[&str] = &[
    "instance_of?",
    "kind_of?",
    "is_a?",
    "eql?",
    "respond_to?",
    "equal?",
    "presence",
    "present?",
];

/// Methods only `NilClass` has on top of `Object` (nil.methods - Object#methods).
const NIL_SPECIFIC_METHODS: &[&str] = &[
    "&", "=~", "^", "rationalize", "to_a", "to_c", "to_f", "to_h", "to_i", "to_r", "|",
];

/// `receiver_instance_exists?`: CamelCase const, `self`, or a literal (not `nil`).
pub(super) fn assume_instance_exists(source: &SourceFile, receiver: Node<'_>) -> bool {
    match receiver.kind() {
        "constant" => !is_screaming_snake_case(node_bytes(source, receiver)),
        "scope_resolution" => receiver
            .child_by_field_name("name")
            .is_some_and(|n| !is_screaming_snake_case(node_bytes(source, n))),
        "self" => true,
        "nil" => false,
        kind => is_literal_kind(kind),
    }
}

fn is_literal_kind(kind: &str) -> bool {
    matches!(
        kind,
        "string"
            | "heredoc_body"
            | "integer"
            | "float"
            | "rational"
            | "complex"
            | "simple_symbol"
            | "dynamic_symbol"
            | "array"
            | "hash"
            | "true"
            | "false"
            | "regex"
    )
}

/// The `check?` + `allowed_method?` path: condition/operator/`!` context and
/// a nil-safe (`AllowedMethods`) callee.
pub(super) fn nil_safe_check(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if !in_nil_check_context(source, node) {
        return false;
    }
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    if call_method_name(source, node) == Some(b"respond_to?") && respond_to_nil_specific(source, node) {
        return false;
    }
    allowed_method(config)
        .iter()
        .any(|m| m.as_bytes() == name)
}

fn respond_to_nil_specific(source: &SourceFile, node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    matches!(args.as_slice(), [a] if a.kind() == "simple_symbol")
        && args.first().is_some_and(|a| {
            let text = node_bytes(source, *a);
            NIL_SPECIFIC_METHODS.iter().any(|m| m.as_bytes() == text)
        })
}

fn allowed_method(config: &CopConfig) -> Vec<String> {
    string_list(config, "AllowedMethods", DEFAULT_ALLOWED_METHODS)
}

pub(super) fn string_list(
    config: &CopConfig,
    key: &str,
    default: &'static [&'static str],
) -> Vec<String> {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| default.iter().map(|s| s.to_string()).collect())
}

pub(super) fn in_nil_check_context(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if is_conditional_kind(parent.kind()) && parent.child_by_field_name("condition") == Some(node) {
        return true;
    }
    if parent.kind() == "binary" {
        return matches!(operator_text(source, parent).as_deref(), Some("&&" | "||"));
    }
    parent.kind() == "unary" && operator_text(source, parent).as_deref() == Some("!")
}

fn is_conditional_kind(kind: &str) -> bool {
    matches!(
        kind,
        "if"
            | "unless"
            | "while"
            | "until"
            | "if_modifier"
            | "unless_modifier"
            | "while_modifier"
            | "until_modifier"
            | "conditional"
    )
}

pub(super) fn operator_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
        .and_then(|v| String::from_utf8(v).ok())
}


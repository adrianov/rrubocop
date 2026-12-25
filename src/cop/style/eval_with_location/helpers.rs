//! Argument-shape analysis and message formatting for EvalWithLocation.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

use super::EVAL_METHODS;

pub fn fmt_msg(method: &str, template: &str, expected: &str, actual: &str) -> String {
    template
        .replace("%method", method)
        .replace("%expected", expected)
        .replace("%actual", actual)
}

pub fn is_eval_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    let name = call_method_name(source, node)?;
    let method = std::str::from_utf8(name).ok()?;
    EVAL_METHODS.contains(&name).then_some(method)
}

pub fn is_string_code(node: Node<'_>) -> bool {
    matches!(node.kind(), "string" | "heredoc_beginning")
}

pub fn special_file(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == b"__FILE__"
}

pub fn special_line(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == b"__LINE__"
}

fn is_variable(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "identifier" | "instance_variable" | "global_variable" | "class_variable"
    )
}

pub fn first_line(node: Node<'_>) -> usize {
    node.start_position().row + 1
}

pub fn string_first_line(code: Node<'_>) -> usize {
    if code.kind() == "heredoc_beginning" {
        // Heredoc body starts on the next line.
        code.start_position().row + 2
    } else {
        first_line(code)
    }
}

/// Check `__LINE__ ± N` form matches the expected offset.
pub fn line_matches(source: &SourceFile, line_node: Node<'_>, diff: i64) -> bool {
    if diff == 0 {
        return special_line(source, line_node);
    }
    let sign = if diff > 0 { "+" } else { "-" };
    let n = diff.unsigned_abs().to_string();
    line_node.kind() == "binary"
        && binary_sign_matches(source, line_node, sign)
        && line_keyword_and_int(source, line_node, &n)
}

/// `__LINE__ ± N` operand pair, in either order.
fn line_keyword_and_int(source: &SourceFile, line_node: Node<'_>, n: &str) -> bool {
    let left = line_node.child_by_field_name("left");
    let right = line_node.child_by_field_name("right");
    let (line_kw, num) = match (left, right) {
        (Some(l), Some(r)) => (l, r),
        _ => return false,
    };
    (special_line(source, line_kw) && is_int(source, num, &n))
        || (is_int(source, line_kw, &n) && special_line(source, num))
}

fn binary_sign_matches(source: &SourceFile, line_node: Node<'_>, sign: &str) -> bool {
    line_node
        .child_by_field_name("operator")
        .is_some_and(|o| node_bytes(source, o) == sign.as_bytes())
}

fn is_int(source: &SourceFile, node: Node<'_>, n: &str) -> bool {
    node.kind() == "integer" && node_bytes(source, node) == n.as_bytes()
}

pub fn expected_line(diff: i64) -> String {
    if diff == 0 {
        "__LINE__".to_string()
    } else {
        format!(
            "__LINE__ {} {}",
            if diff > 0 { "+" } else { "-" },
            diff.unsigned_abs()
        )
    }
}

/// `__LINE__` text the cop wants for the string/code first line.
pub fn missing_line_str(_source: &SourceFile, node: Node<'_>, code: Node<'_>) -> String {
    let last = node
        .child_by_field_name("arguments")
        .and_then(|a| a.children(&mut a.walk()).filter(|c| c.is_named()).last())
        .unwrap_or(node);
    let diff = (string_first_line(code) as i64) - (first_line(last) as i64);
    expected_line(diff)
}

/// Only `eval` without a receiver (or an explicit `Kernel` receiver) counts.
pub fn kernel_receiver(source: &SourceFile, node: Node<'_>) -> bool {
    call_receiver(node).is_none_or(|r| node_bytes(source, r) == b"Kernel")
}

fn binary_operator(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    node.child_by_field_name("operator")
        .map(|o| node_bytes(source, o).to_vec())
        .unwrap_or_default()
}

/// Skippable `__LINE__` argument shapes: variables, calls, non-`+` binaries.
pub fn skippable_line_form(source: &SourceFile, line_node: Node<'_>) -> bool {
    if is_variable(line_node) && !special_line(source, line_node) {
        return true;
    }
    let kind = line_node.kind();
    if matches!(kind, "call" | "command" | "command_call" | "unary") {
        return true;
    }
    kind == "binary" && binary_operator(source, line_node) != b"+"
}

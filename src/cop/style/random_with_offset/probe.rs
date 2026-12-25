//! Rand-call probing primitives for RandomWithOffset.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, named_kids, node_bytes};
use crate::parse::source::SourceFile;

/// `nil` / `Random` / `Kernel` receiver (optionally `::`-prefixed constants).
pub(super) fn rand_receiver_ok(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" | "scope_resolution" => {
            is_const_named(source, node, b"Random") || is_const_named(source, node, b"Kernel")
        }
        _ => false,
    }
}

fn parse_int(bytes: &[u8]) -> Option<i128> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

pub(super) fn int_value(source: &SourceFile, node: Node<'_>) -> Option<i128> {
    match node.kind() {
        "integer" => parse_int(node_bytes(source, node)),
        // `-N` folds into a negative integer for RuboCop's parser
        "unary" => {
            let op = node_bytes(source, node.child_by_field_name("operator")?);
            if op != b"-" {
                return None;
            }
            let operand = node.child_by_field_name("operand")?;
            parse_int(node_bytes(source, operand))
        }
        _ => None,
    }
}

/// A `rand(6)` / `rand(1..5)` call (also `Random.rand(...)`, `Kernel.rand(...)`).
pub(super) fn rand_call(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command") || call_method_name(source, node) != Some(b"rand")
    {
        return false;
    }
    let recv_ok = call_receiver(node).is_none_or(|r| rand_receiver_ok(source, r));
    recv_ok && argument_list(node).is_some_and(|a| !a.is_empty())
}

pub(super) fn argument_list(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    let args = node.child_by_field_name("arguments")?;
    Some(named_kids(args))
}

fn range_bounds(source: &SourceFile, node: Node<'_>) -> Option<(i128, i128, bool)> {
    if node.kind() != "range" {
        return None;
    }
    let begin = int_value(source, node.child_by_field_name("begin")?)?;
    let end = int_value(source, node.child_by_field_name("end")?)?;
    let exclusive = node_bytes(source, node.child_by_field_name("operator")?) == b"...";
    Some((begin, end, exclusive))
}

/// Boundaries `(lo, hi)` of the random span: `rand(n)` → `(0, n-1)`,
/// `rand(a..b)` → `(a, b)`, `rand(a...b)` → `(a, b-1)`.
pub(super) fn rand_arg_bounds(source: &SourceFile, node: Node<'_>) -> Option<(i128, i128)> {
    let args = argument_list(node)?;
    match args.as_slice() {
        [only] => match only.kind() {
            "integer" | "unary" => {
                let v = int_value(source, *only)?;
                Some((0, v - 1))
            }
            "range" => {
                let (lo, hi, exclusive) = range_bounds(source, *only)?;
                Some((lo, if exclusive { hi - 1 } else { hi }))
            }
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn rand_prefix(source: &SourceFile, rand: Node<'_>) -> String {
    match call_receiver(rand) {
        Some(r) if rand_receiver_ok(source, r) => {
            format!(
                "{}.rand",
                String::from_utf8_lossy(&source.as_bytes()[r.start_byte()..r.end_byte()])
            )
        }
        _ => "rand".to_string(),
    }
}

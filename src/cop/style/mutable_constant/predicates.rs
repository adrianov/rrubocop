//! Node predicates deciding whether an expression is already immutable.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn is_string_like(kind: &str) -> bool {
    matches!(kind, "string" | "subshell" | "heredoc_beginning" | "string_array")
}

pub(super) fn is_plain_int_float(kind: &str) -> bool {
    matches!(kind, "integer" | "float")
}

pub(super) fn is_const_read(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn cbase_or_global_const(source: &SourceFile, recv: Option<Node<'_>>, name: &[u8]) -> bool {
    recv.is_some_and(|r| is_const_named(source, r, name))
}

/// `Struct.new` / `::Struct.new` call, optionally with a block.
fn struct_new(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"new")
        && cbase_or_global_const(source, call_receiver(node), b"Struct")
}

fn struct_new_block(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "block" | "do_block") {
        return false;
    }
    node.parent().is_some_and(|p| struct_new(source, p))
}

fn env_index(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "element_reference"
        && cbase_or_global_const(source, node.child_by_field_name("object"), b"ENV")
}

fn env_index_or(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "binary" {
        return false;
    }
    let is_or = node
        .child_by_field_name("operator")
        .is_some_and(|op| node_bytes(source, op) == b"||");
    if !is_or {
        return false;
    }
    node.child_by_field_name("left").is_some_and(|left| env_index(source, left))
}

fn comparison_op(op: &[u8]) -> bool {
    matches!(op, b"==" | b"===" | b"!=" | b"<=" | b">=" | b"<" | b">")
}

fn numeric_operand(kind: &str) -> bool {
    is_plain_int_float(kind)
}

pub(super) fn operation_produces_immutable(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        _ if is_const_read(node) => true,
        "call" | "command" | "command_call" => call_immutable(source, node),
        "block" | "do_block" => block_immutable(source, node),
        "binary" => binary_immutable(source, node),
        "element_reference" => env_index(source, node),
        _ => false,
    }
}

fn call_immutable(source: &SourceFile, node: Node<'_>) -> bool {
    let meth = call_method_name(source, node);
    meth == Some(b"freeze")
        || matches!(meth, Some(b"count" | b"length" | b"size"))
        || struct_new(source, node)
}

fn block_immutable(source: &SourceFile, node: Node<'_>) -> bool {
    struct_new_block(source, node)
        || node.parent().is_some_and(|p| {
            matches!(call_method_name(source, p), Some(b"count" | b"length" | b"size"))
        })
}

fn binary_immutable(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(op) = node.child_by_field_name("operator") else {
        return false;
    };
    let opb = node_bytes(source, op);
    if comparison_op(opb) || or_with_env_left(opb, source, node) {
        return true;
    }
    numeric_binary_immutable(opb, numeric_side(node, "left"), numeric_side(node, "right"))
}

/// `||` whose left side reads ENV/`index`.
fn or_with_env_left(opb: &[u8], source: &SourceFile, node: Node<'_>) -> bool {
    opb == b"||"
        && node
            .child_by_field_name("left")
            .is_some_and(|l| env_index_or(source, l))
}

fn numeric_side(node: Node<'_>, field: &str) -> bool {
    node.child_by_field_name(field)
        .is_some_and(|l| numeric_operand(l.kind()))
}

fn numeric_binary_immutable(op: &[u8], lnum: bool, rnum: bool) -> bool {
    match op {
        b"+" | b"-" | b"*" | b"**" | b"/" | b"%" => lnum || rnum,
        b"<<" => lnum,
        _ => false,
    }
}

/// Inner literal of `(expr)`: range/regex stay mutable only before 3.0.
pub(super) fn parenthesized_range(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .next()
        .is_some_and(|inner| matches!(inner.kind(), "regex" | "range"))
}

/// Literals immutable under every target version (strict style).
pub(super) fn immutable_literal(value: Node<'_>) -> bool {
    matches!(
        value.kind(),
        "integer" | "float" | "rational" | "imaginary" | "simple_symbol" | "nil" | "true" | "false"
    )
}

/// Expression under a `*splat` (`CONST = *list`).
pub(super) fn splat_operand(value: Node<'_>) -> Option<Node<'_>> {
    (value.kind() == "splat_argument").then(|| value.named_child(0))?
}

/// Kinds that need parentheses before `.freeze` (`+a` → `(+a).freeze`).
pub(super) fn wrap_in_parens(value: Node<'_>) -> bool {
    matches!(
        value.kind(),
        "unary" | "binary" | "operator_assignment" | "splat_argument"
    )
}

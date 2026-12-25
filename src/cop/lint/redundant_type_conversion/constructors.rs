//! Constructor-detection (`Integer(x)`, `String.new`, `Array[...]`) for
//! `Lint/RedundantTypeConversion`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named, named_kids, node_bytes};
use crate::parse::source::SourceFile;

/// The receiver produces a fresh value of the target type, so the conversion
/// on top is redundant.
pub(super) fn constructor(source: &SourceFile, receiver: Option<Node<'_>>, method: &[u8]) -> bool {
    let Some(receiver) = receiver else {
        return false;
    };
    match receiver.kind() {
        "element_reference" => element_reference_constructor(source, receiver, method),
        "call" => {
            !constructor_suppresses_exceptions(source, receiver) && call_constructor(source, receiver, method)
        }
        _ => false,
    }
}

fn element_reference_constructor(source: &SourceFile, receiver: Node<'_>, method: &[u8]) -> bool {
    if !matches!(method, b"to_a" | b"to_h" | b"to_set") {
        return false;
    }
    let name = match method {
        b"to_a" => "Array",
        b"to_h" => "Hash",
        _ => "Set",
    };
    element_reference_const(source, receiver, name)
}

fn call_constructor(source: &SourceFile, receiver: Node<'_>, method: &[u8]) -> bool {
    match method {
        b"to_s" => const_method(source, receiver, &["String"], &[b"new"]),
        b"to_i" => const_method(source, receiver, &["Integer"], &[]),
        b"to_f" => const_method(source, receiver, &["Float"], &[]),
        b"to_d" => const_method(source, receiver, &["BigDecimal"], &[]),
        b"to_r" => const_method(source, receiver, &["Rational"], &[]),
        b"to_c" => const_method(source, receiver, &["Complex"], &[]),
        b"to_a" => const_method(source, receiver, &["Array"], &[b"new"]),
        b"to_h" => const_method(source, receiver, &["Hash"], &[b"new"]),
        b"to_set" => const_method(source, receiver, &["Set"], &[b"new"]),
        _ => false,
    }
}

/// `String.new(x)` (const receiver) or `Integer(x)` (Kernel: `method` field is the
/// constant itself) — both count as that type's constructor.
fn const_method(source: &SourceFile, receiver: Node<'_>, names: &[&str], methods: &[&[u8]]) -> bool {
    matches_constructor_name(source, receiver, names)
        && (bare_kernel_constructor(receiver) || allowed_new_method(source, receiver, methods))
}

fn matches_constructor_name(source: &SourceFile, receiver: Node<'_>, names: &[&str]) -> bool {
    const_receiver_matches(source, receiver, names) || method_field_is_named_const(source, receiver, names)
}

fn const_receiver_matches(source: &SourceFile, receiver: Node<'_>, names: &[&str]) -> bool {
    call_receiver(receiver)
        .is_some_and(|c| names.iter().any(|n| is_const_named(source, c, n.as_bytes())))
}

fn method_field_is_named_const(source: &SourceFile, receiver: Node<'_>, names: &[&str]) -> bool {
    receiver
        .child_by_field_name("method")
        .filter(|m| m.kind() == "constant")
        .is_some_and(|m| names.iter().any(|n| node_bytes(source, m) == n.as_bytes()))
}

fn bare_kernel_constructor(receiver: Node<'_>) -> bool {
    receiver
        .child_by_field_name("method")
        .is_some_and(|m| m.kind() == "constant")
}

fn allowed_new_method(source: &SourceFile, receiver: Node<'_>, methods: &[&[u8]]) -> bool {
    methods.iter().any(|m| Some(*m) == call_method_name(source, receiver))
}

fn element_reference_const(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    let object = node.child_by_field_name("object");
    object.is_some_and(|o| is_const_named(source, o, name.as_bytes()))
}

/// `Integer(var, exception: false)` may return `nil`; the chain is not redundant.
pub(super) fn constructor_suppresses_exceptions(source: &SourceFile, receiver: Node<'_>) -> bool {
    argument_nodes(receiver).iter().any(|arg| suppresses(source, arg))
}

fn suppresses(source: &SourceFile, arg: &Node<'_>) -> bool {
    match arg.kind() {
        // `Integer(x, exception: false)` — kwargs arrive as a bare pair or a hash.
        "pair" => is_exception_false_pair(source, arg),
        "hash" => named_kids(*arg)
            .iter()
            .any(|pair| pair.kind() == "pair" && is_exception_false_pair(source, pair)),
        _ => false,
    }
}

fn is_exception_false_pair(source: &SourceFile, pair: &Node<'_>) -> bool {
    matches!(
        (pair.child_by_field_name("key"), pair.child_by_field_name("value")),
        (Some(k), Some(v)) if node_bytes(source, k) == b"exception" && v.kind() == "false"
    )
}

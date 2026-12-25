//! Empty-array initializer detection for Style/MapIntoArray:
//! `[]`, `Array.new([])`, `Array[]`, `Array([])`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

/// `[]`, `Array.new`/`Array.new([])`, `Array[]`, `Array([])`.
pub(super) fn empty_array_rhs(source: &SourceFile, rhs: Node<'_>) -> bool {
    match rhs.kind() {
        "array" => named_elements(rhs).is_empty(),
        "call" | "command" | "command_call" => array_call_rhs(source, rhs),
        _ => false,
    }
}

fn array_call_rhs(source: &SourceFile, rhs: Node<'_>) -> bool {
    match call_method_name(source, rhs) {
        Some(b"new") => {
            array_receiver(rhs, source)
                && named_elements(rhs)
                    .iter()
                    .all(|a| a.kind() == "array" && named_elements(*a).is_empty())
        }
        Some(b"[]") => array_receiver(rhs, source),
        Some(b"Array") => wrapped_empty_array(rhs),
        _ => false,
    }
}

pub(super) fn named_elements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

/// Receiver spelled `Array` (plain, `::Array`, or `X::Array`-qualified).
fn array_receiver(rhs: Node<'_>, source: &SourceFile) -> bool {
    rhs.child_by_field_name("receiver").is_some_and(|r| {
        let t = node_bytes(source, r);
        t == b"Array" || t == b"::Array" || t.ends_with(b"::Array")
    })
}

/// `Array([])` — the sole argument is an empty array literal.
fn wrapped_empty_array(rhs: Node<'_>) -> bool {
    let elems = named_elements(rhs);
    elems.len() == 1 && elems[0].kind() == "array" && named_elements(elems[0]).is_empty()
}

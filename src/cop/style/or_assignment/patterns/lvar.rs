//! Lvar assignment tracking for OrAssignment conditions.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

fn assigns_name(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    if node.kind() != "assignment" {
        return false;
    }
    node.child_by_field_name("left")
        .is_some_and(|left| left.kind() == "identifier" && node_bytes(source, left) == name)
}

fn lvar_assigned_walk(
    source: &SourceFile,
    node: Node<'_>,
    pos: usize,
    name: &[u8],
    found: &mut bool,
) -> bool {
    if node.start_byte() >= pos {
        return false;
    }
    if assigns_name(source, node, name) {
        *found = true;
        return true;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if lvar_assigned_walk(source, child, pos, name, found) {
            return true;
        }
    }
    false
}

/// A local variable in a condition is only an lvar if the name was already
/// assigned earlier (otherwise Ruby parses it as a method call — RuboCop sees
/// a `send`, not an `lvar`, and does not match).
pub(super) fn lvar_assigned_before(
    source: &SourceFile,
    scope: Node<'_>,
    pos: usize,
    name: &[u8],
) -> bool {
    let mut found = false;
    lvar_assigned_walk(source, scope, pos, name, &mut found);
    found
}

pub(super) fn enclosing_scope<'a>(node: Node<'a>) -> Node<'a> {
    let mut cur = node;
    while let Some(p) = cur.parent() {
        if matches!(
            p.kind(),
            "method"
                | "singleton_method"
                | "do_block"
                | "block"
                | "lambda"
                | "class"
                | "module"
                | "singleton_class"
                | "program"
        ) {
            return p;
        }
        cur = p;
    }
    cur
}

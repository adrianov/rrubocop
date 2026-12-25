//! Condition-subtree usage analysis for FetchEnvVar.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

const COMPARISON_OPS: &[&[u8]] = &[
    b"==", b"!=", b"<", b">", b"<=", b">=", b"<=>", b"===", b"=~", b"eql?", b"equal?",
];

pub(crate) fn is_comparison(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "binary" => {
            let op = node
                .child_by_field_name("operator")
                .map(|o| node_bytes(source, o).to_vec());
            op.as_deref().is_some_and(|op| COMPARISON_OPS.contains(&op))
        }
        "call" | "command" | "command_call" => {
            call_method_name(source, node)
                .map(|m| COMPARISON_OPS.contains(&m))
                .unwrap_or(false)
        }
        _ => false,
    }
}

fn is_predicate(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node)
        .is_some_and(|m| m.ends_with(b"?"))
}

pub(crate) fn used_in_condition(source: &SourceFile, node: Node<'_>, condition: Node<'_>) -> bool {
    match condition.kind() {
        "assignment" | "operator_assignment" => partial_matched(source, node, condition),
        kind if matches!(kind, "binary" | "call" | "command" | "command_call") => {
            if is_comparison(source, condition) || is_predicate(source, condition) {
                contains_descendant(condition, node)
            } else {
                false
            }
        }
        _ => contains_descendant(condition, node),
    }
}

pub(crate) fn same_nodes(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    a.kind() == b.kind() && node_bytes(source, a) == node_bytes(source, b)
}

/// Every named child of node appears among the condition's named children.
fn partial_matched(source: &SourceFile, node: Node<'_>, condition: Node<'_>) -> bool {
    let mut cur = node.walk();
    let node_children: Vec<_> = node.named_children(&mut cur).collect();
    if node_children.is_empty() {
        return false;
    }
    let mut ccur = condition.walk();
    let cond_children: Vec<_> = condition.named_children(&mut ccur).collect();
    node_children
        .iter()
        .all(|c| cond_children.iter().any(|cc| same_nodes(source, *c, *cc)))
}

fn contains_descendant(root: Node<'_>, node: Node<'_>) -> bool {
    let target = (node.start_byte(), node.end_byte());
    let mut found = false;
    let mut stack = vec![root];
    while let Some(cur) = stack.pop() {
        if found {
            break;
        }
        if cur.id() == node.id() {
            found = true;
            break;
        }
        if cur.start_byte() > target.1 || cur.end_byte() < target.0 {
            continue;
        }
        let mut c = cur.walk();
        stack.extend(cur.children(&mut c));
    }
    found
}

//! Condition-subtree usage analysis for FetchEnvVar.

use tree_sitter::Node;

use crate::cop::CopConfig;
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
        "call" | "command" | "command_call" => call_method_name(source, node)
            .map(|m| COMPARISON_OPS.contains(&m))
            .unwrap_or(false),
        _ => false,
    }
}

fn is_predicate(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node).is_some_and(|m| m.ends_with(b"?"))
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

const MSG_WITH_NIL: &str = "Use `ENV.fetch(%key, nil)` instead of `ENV[%key]`.";
const MSG_WITHOUT_NIL: &str = "Use `ENV.fetch(%key)` instead of `ENV[%key]`.";

fn element_recv<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("receiver")
        .or_else(|| node.child_by_field_name("object"))
}

/// Index expression of an `element_reference` (second named child).
fn element_index<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let recv = element_recv(node)?;
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.id() != recv.id())
        .next()
}

pub(super) fn env_bracket<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "element_reference" {
        return None;
    }
    // `(const nil? :ENV)` — plain constant only (::ENV is not matched, parity).
    let recv = element_recv(node)?;
    if recv.kind() != "constant" || node_bytes(source, recv) != b"ENV" {
        return None;
    }
    element_index(node)
}

pub(super) fn allowed_var(source: &SourceFile, config: &CopConfig, name: Node<'_>) -> bool {
    let Some(content) = string_content(source, name) else {
        return false;
    };
    config
        .options
        .get("AllowedVars")
        .and_then(|v| v.as_sequence())
        .is_some_and(|list| list.iter().filter_map(|x| x.as_str()).any(|s| s == content))
}

fn string_content(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if child.kind() == "string_content" {
            out.extend_from_slice(node_bytes(source, child));
        }
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

/// Offense message for a flagged `ENV[...]`.
pub(super) fn fetch_msg(default_to_nil: bool, key: &str) -> String {
    let template = if default_to_nil {
        MSG_WITH_NIL
    } else {
        MSG_WITHOUT_NIL
    };
    template.replace("%key", key)
}

/// Replacement code for the flagged `ENV[...]`.
pub(super) fn new_code(source: &SourceFile, name: Node<'_>, default_to_nil: bool) -> String {
    let key = String::from_utf8_lossy(node_bytes(source, name));
    if default_to_nil {
        format!("ENV.fetch({key}, nil)")
    } else {
        format!("ENV.fetch({key})")
    }
}

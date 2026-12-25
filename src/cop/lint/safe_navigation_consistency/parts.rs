//! Consistency analysis (`&.` vs `.`) for `Lint/SafeNavigationConsistency`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_safe_navigation, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;


/// Methods only `NilClass` has on top of `Object` (nil.methods - Object#methods).
const NIL_METHODS: &[&str] = &[
    "&", "=~", "^", "rationalize", "to_a", "to_c", "to_f", "to_h", "to_i", "to_r", "|", "to_d",
];

#[derive(Default)]
struct Indices {
    csend_in_and: Option<usize>,
    csend_in_or: Option<usize>,
    send_in_and: Option<usize>,
    send_in_or: Option<usize>,
}

pub(super) fn find_consistent_parts(
    source: &SourceFile,
    group: &[Node<'_>],
    nil_methods: &[String],
) -> Option<(&'static str, usize)> {
    let idx = most_left_indices(source, group, nil_methods);
    if let (Some(a), Some(b)) = (idx.csend_in_and, idx.csend_in_or) {
        if a < b {
            return None;
        }
    }
    if let Some(csend_and) = idx.csend_in_and {
        return Some((".", begin_dot_group(&idx, csend_and)));
    }
    if let (Some(send_or), Some(csend_or)) = (idx.send_in_or, idx.csend_in_or) {
        return Some(dot_or_safe_nav(send_or, csend_or));
    }
    if let (Some(send_and), Some(csend_or)) = (idx.send_in_and, idx.csend_in_or) {
        if send_and < csend_or {
            return Some((".", csend_or));
        }
    }
    None
}

fn begin_dot_group(idx: &Indices, csend_and: usize) -> usize {
    match idx.send_in_and {
        Some(send_and) => send_and.min(csend_and) + 1,
        None => csend_and + 1,
    }
}

fn dot_or_safe_nav(send_or: usize, csend_or: usize) -> (&'static str, usize) {
    if send_or < csend_or {
        (".", send_or + 1)
    } else {
        ("&.", csend_or + 1)
    }
}

fn most_left_indices(source: &SourceFile, group: &[Node<'_>], nil_methods: &[String]) -> Indices {
    let mut idx = Indices::default();
    for (i, &operand) in group.iter().enumerate() {
        update_indices(source, operand, i, nil_methods, &mut idx);
    }
    idx
}

fn update_indices(
    source: &SourceFile,
    operand: Node<'_>,
    i: usize,
    nil_methods: &[String],
    idx: &mut Indices,
) {
    let csend = call_safe_navigation(operand);
    let in_and = operand_in_and(source, operand);
    let in_or = operand_in_or(source, operand);
    let not_nilable = !nilable(source, operand, nil_methods);
    idx.csend_in_and = first_seen(idx.csend_in_and, in_and && csend, i);
    idx.csend_in_or = first_seen(idx.csend_in_or, in_or && csend, i);
    idx.send_in_and = first_seen(idx.send_in_and, in_and && not_nilable, i);
    idx.send_in_or = first_seen(idx.send_in_or, in_or && not_nilable, i);
}

/// Record the leftmost index satisfying `cond`.
fn first_seen(cur: Option<usize>, cond: bool, i: usize) -> Option<usize> {
    cur.or(cond.then_some(i))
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

fn operand_in_and(source: &SourceFile, node: Node<'_>) -> bool {
    operand_in_kind(source, node, b"&&")
}

fn operand_in_or(source: &SourceFile, node: Node<'_>) -> bool {
    operand_in_kind(source, node, b"||")
}

fn operand_in_kind(source: &SourceFile, node: Node<'_>, kind: &[u8]) -> bool {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if p.kind() == "parenthesized_statements" && p.named_child_count() == 1 {
            parent = p.parent();
            continue;
        }
        if p.kind() == "binary" {
            return binary_operator(source, p).is_some_and(|op| op == kind);
        }
        return false;
    }
    false
}

fn binary_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn nilable(source: &SourceFile, node: Node<'_>, nil_methods: &[String]) -> bool {
    if call_safe_navigation(node) {
        return true;
    }
    call_method_name(source, node)
        .is_some_and(|name| nil_method_known(name, nil_methods))
}

fn nil_method_known(name: &[u8], nil_methods: &[String]) -> bool {
    NIL_METHODS.iter().any(|m| m.as_bytes() == name)
        || nil_methods.iter().any(|m| m.as_bytes() == name)
}

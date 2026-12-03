//! Detects reads of the last match (`$~`, `$1`, `Regexp.last_match`) after a condition.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant, is_const_named, node_bytes};
use crate::parse::source::SourceFile;

use super::matcher::is_match_expr;

const SCOPES: &[&str] = &["method", "singleton_method", "class", "module"];

pub fn scope_root(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node;
    loop {
        if SCOPES.contains(&cur.kind()) {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

pub fn scope_body(scope: Node<'_>) -> Option<Node<'_>> {
    scope
        .child_by_field_name("body")
        .or_else(|| scope.named_child(2))
}

pub fn program_root(mut node: Node<'_>) -> Node<'_> {
    while let Some(parent) = node.parent() {
        node = parent;
    }
    node
}

fn last_match_ref(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "global_variable" => {
            let name = node_bytes(source, node);
            matches!(name, b"$~" | b"$MATCH" | b"$PREMATCH" | b"$POSTMATCH")
                || (name.len() == 2 && name[0] == b'$' && name[1].is_ascii_digit())
        }
        "call" | "command" => {
            call_method_name(source, node) == Some(b"last_match")
                && call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Regexp"))
        }
        _ => false,
    }
}

/// Start of the next match expression after `start` in the same scope.
fn next_match_start(source: &SourceFile, start: usize, body: Node<'_>, scope: Option<Node<'_>>) -> usize {
    let mut end = usize::MAX;
    for_each_descendant(body, |n| {
        if scope_root(n) == scope && is_match_expr(source, n).is_some() && n.start_byte() > start {
            end = end.min(n.start_byte());
        }
    });
    end
}

pub fn last_match_used(
    source: &SourceFile,
    hit: Node<'_>,
    body: Node<'_>,
    scope: Option<Node<'_>>,
) -> bool {
    let start = hit.start_byte();
    let end = next_match_start(source, start, body, scope);
    let mut seen = false;
    for_each_descendant(body, |n| {
        seen |= (start..end).contains(&n.start_byte())
            && scope_root(n) == scope
            && last_match_ref(source, n);
    });
    seen
}

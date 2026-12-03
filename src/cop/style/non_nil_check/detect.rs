use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(String, String)> {
    if nil_comparison_blocks(config) {
        return None;
    }
    let recv = not_eq_nil(source, node)?;
    if ignored_in_predicate(source, node) {
        return None;
    }
    let recv_txt = node_text(source, recv);
    if config.get_bool("IncludeSemanticChanges", false) {
        Some((
            "Explicit non-nil checks are usually redundant.".to_string(),
            recv_txt,
        ))
    } else {
        Some((
            format!("Prefer `!{recv_txt}.nil?` over `{recv_txt} != nil`."),
            format!("!{recv_txt}.nil?"),
        ))
    }
}

fn is_nil(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "nil" || node_bytes(source, node) == b"nil"
}

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn not_eq_nil<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "binary" || binary_op(source, node)? != b"!=" {
        return None;
    }
    let right = node.child_by_field_name("right")?;
    is_nil(source, right)
        .then(|| node.child_by_field_name("left"))
        .flatten()
}

fn enclosing_method(mut node: Node<'_>) -> Option<Node<'_>> {
    while let Some(p) = node.parent() {
        if matches!(p.kind(), "method" | "singleton_method") {
            return Some(p);
        }
        node = p;
    }
    None
}

fn last_body_stmt(method: Node<'_>) -> Option<Node<'_>> {
    let body = method.child_by_field_name("body")?;
    if matches!(body.kind(), "begin" | "body_statement") {
        let mut cur = body.walk();
        body.named_children(&mut cur).last()
    } else {
        Some(body)
    }
}

fn ignored_in_predicate(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = enclosing_method(node) else {
        return false;
    };
    let Some(name) = method
        .child_by_field_name("name")
        .map(|n| node_bytes(source, n))
    else {
        return false;
    };
    name.ends_with(b"?") && last_body_stmt(method).is_some_and(|last| last.id() == node.id())
}

fn nil_comparison_blocks(config: &CopConfig) -> bool {
    config.get_str("Style/NilComparison/EnforcedStyle", "") == "comparison"
        && config.get_bool("Style/NilComparison/Enabled", false)
}

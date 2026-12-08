//! Condition / branch helpers for boolean-literal `if` detection.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_safe_navigation, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn has_elsif(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).any(|c| c.kind() == "elsif")
}

pub(super) fn bool_branches(node: Node<'_>) -> bool {
    then_expr(node)
        .zip(else_expr(node))
        .is_some_and(|(t, e)| bool_pair(t, e))
}

pub(super) fn condition(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("condition").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).next()
    })
}

pub(super) fn ternary_parts(node: Node<'_>) -> Option<(Node<'_>, Node<'_>, Node<'_>)> {
    let mut cur = node.walk();
    let kids: Vec<_> = node.named_children(&mut cur).collect();
    (kids.len() >= 3).then(|| (kids[0], kids[1], kids[2]))
}

pub(super) fn qmark(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|c| c.kind() == "?")
}

pub(super) fn keyword_node<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|c| {
        matches!(
            source.as_bytes().get(c.start_byte()..c.end_byte()),
            Some(b"if" | b"unless")
        )
    })
}

pub(super) fn bool_pair(a: Node<'_>, b: Node<'_>) -> bool {
    matches!(
        (a.kind(), b.kind()),
        ("true", "false") | ("false", "true")
    )
}

fn then_expr(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("consequence")
        .or_else(|| child_kind(node, "then"))
        .and_then(unwrap_body)
}

fn else_expr(node: Node<'_>) -> Option<Node<'_>> {
    let else_n = child_kind(node, "else")?;
    let mut cur = else_n.walk();
    else_n
        .named_children(&mut cur)
        .find(|c| c.kind() != "else")
        .and_then(unwrap_body)
}

fn child_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).find(|c| c.kind() == kind)
}

fn unwrap_body(node: Node<'_>) -> Option<Node<'_>> {
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .find(|c| !matches!(c.kind(), "then" | "else"))
    } else {
        Some(node)
    }
}

pub(super) fn return_boolean_value(source: &SourceFile, cond: Node<'_>, config: &CopConfig) -> bool {
    match cond.kind() {
        "begin" | "parenthesized_statements" => first_child(cond)
            .is_some_and(|c| return_boolean_value(source, c, config)),
        "binary" if is_op(source, cond, b"||") => both_sides_bool(source, cond, config),
        "binary" if is_op(source, cond, b"&&") => cond
            .child_by_field_name("right")
            .is_some_and(|n| return_boolean_value(source, n, config)),
        _ => assume_boolean(source, cond, config),
    }
}

fn both_sides_bool(source: &SourceFile, cond: Node<'_>, config: &CopConfig) -> bool {
    cond.child_by_field_name("left")
        .is_some_and(|n| return_boolean_value(source, n, config))
        && cond
            .child_by_field_name("right")
            .is_some_and(|n| return_boolean_value(source, n, config))
}

fn first_child(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).next()
}

fn is_op(source: &SourceFile, node: Node<'_>, op: &[u8]) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && node_bytes(source, c) == op)
}

fn assume_boolean(source: &SourceFile, cond: Node<'_>, config: &CopConfig) -> bool {
    match cond.kind() {
        "binary" => comparison_binary(source, cond),
        "call" => predicate_call(source, cond, config),
        "unary" => double_negation(source, cond),
        _ => false,
    }
}

fn comparison_binary(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| {
        !c.is_named()
            && matches!(
                node_bytes(source, c),
                b"==" | b"!=" | b"===" | b"<=>" | b"<" | b"<=" | b">" | b">=" | b"=~" | b"!~"
            )
    })
}

fn predicate_call(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    // RuboCop matches `send`, not `csend` (`&.include?` is not a boolean assume).
    if call_safe_navigation(node) {
        return false;
    }
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    !allowed_method(config, name) && (name.ends_with(b"?") || name == b"!")
}

fn double_negation(source: &SourceFile, node: Node<'_>) -> bool {
    node_bytes(source, node).starts_with(b"!!")
        && first_child(node).is_some_and(|c| c.kind() == "unary")
}

fn allowed_method(config: &CopConfig, name: &[u8]) -> bool {
    match config.options.get("AllowedMethods") {
        Some(serde_yml::Value::Sequence(items)) => items
            .iter()
            .any(|v| v.as_str().is_some_and(|s| s.as_bytes() == name)),
        None => matches!(name, b"infinite?" | b"nonzero?"),
        _ => false,
    }
}

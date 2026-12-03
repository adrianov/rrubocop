//! Preferred inverted condition text for Style/InvertibleUnlessCondition messages.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::parse::source::SourceFile;

pub(super) fn preferred_condition(
    source: &SourceFile,
    node: Node<'_>,
    inverses: &HashMap<&str, &str>,
) -> String {
    match node.kind() {
        "begin" | "parenthesized_statements" => wrapped_preferred(source, node, inverses),
        "unary" => preferred_unary(source, node),
        "call" => preferred_call(source, node, inverses),
        "binary" => preferred_binary(source, node, inverses),
        _ => text(source, node),
    }
}

fn wrapped_preferred(
    source: &SourceFile,
    node: Node<'_>,
    inverses: &HashMap<&str, &str>,
) -> String {
    let inner = node
        .named_children(&mut node.walk())
        .next()
        .map(|c| preferred_condition(source, c, inverses))
        .unwrap_or_default();
    format!("({inner})")
}

fn preferred_unary(source: &SourceFile, node: Node<'_>) -> String {
    let mut negate = false;
    let mut operand = None;
    for child in node.children(&mut node.walk()) {
        if !child.is_named() && matches!(child.kind(), "!" | "not") {
            negate = true;
        } else if child.is_named() {
            operand = Some(child);
        }
    }
    if negate {
        if let Some(operand) = operand {
            return text(source, operand);
        }
    }
    let raw = text(source, node);
    raw.strip_prefix('!')
        .or_else(|| raw.strip_prefix("not "))
        .unwrap_or(&raw)
        .to_string()
}

fn preferred_call(
    source: &SourceFile,
    node: Node<'_>,
    inverses: &HashMap<&str, &str>,
) -> String {
    let method = method_name(source, node);
    if method == "!" || method == "not" {
        return node
            .child_by_field_name("receiver")
            .map(|r| text(source, r))
            .unwrap_or_default();
    }
    let Some(inverse) = inverses.get(method.as_str()) else {
        return text(source, node);
    };
    rewrite_call(source, node, inverse)
}

fn method_name(source: &SourceFile, node: Node<'_>) -> String {
    node.child_by_field_name("method")
        .map(|m| text(source, m))
        .unwrap_or_default()
}

fn rewrite_call(source: &SourceFile, node: Node<'_>, inverse: &str) -> String {
    let dotted = node
        .child_by_field_name("receiver")
        .map(|r| format!("{}.", text(source, r)))
        .unwrap_or_default();
    match node.child_by_field_name("arguments") {
        None => format!("{dotted}{inverse}"),
        Some(args) if text(source, args).starts_with('(') => {
            format!("{dotted}{inverse}({})", arg_list(source, args))
        }
        Some(args) => format!("{dotted}{inverse} {}", arg_list(source, args)),
    }
}

fn preferred_binary(
    source: &SourceFile,
    node: Node<'_>,
    inverses: &HashMap<&str, &str>,
) -> String {
    let op = operator_text(source, node);
    if matches!(op.as_str(), "&&" | "and" | "||" | "or") {
        return preferred_logical(source, node, &op, inverses);
    }
    match inverses.get(op.as_str()) {
        Some(inverse) => format!(
            "{} {inverse} {}",
            side_text(source, node, "left"),
            side_text(source, node, "right")
        ),
        None => text(source, node),
    }
}

fn operator_text(source: &SourceFile, node: Node<'_>) -> String {
    node.child_by_field_name("operator")
        .map(|o| text(source, o))
        .unwrap_or_default()
}

fn side_text(source: &SourceFile, node: Node<'_>, field: &str) -> String {
    node.child_by_field_name(field)
        .map(|n| text(source, n))
        .unwrap_or_default()
}

fn preferred_logical(
    source: &SourceFile,
    parent: Node<'_>,
    op: &str,
    inverses: &HashMap<&str, &str>,
) -> String {
    let inv_op = match op {
        "&&" => "||",
        "and" => "or",
        "||" => "&&",
        _ => "and",
    };
    let lhs = parent
        .child_by_field_name("left")
        .map(|l| preferred_operand(source, parent, l, inverses))
        .unwrap_or_default();
    let rhs = parent
        .child_by_field_name("right")
        .map(|r| preferred_operand(source, parent, r, inverses))
        .unwrap_or_default();
    format!("{lhs} {inv_op} {rhs}")
}

fn preferred_operand(
    source: &SourceFile,
    parent: Node<'_>,
    operand: Node<'_>,
    inverses: &HashMap<&str, &str>,
) -> String {
    let preferred = preferred_condition(source, operand, inverses);
    if parenthesize_inverted(parent, operand) {
        format!("({preferred})")
    } else {
        preferred
    }
}

fn parenthesize_inverted(parent: Node<'_>, operand: Node<'_>) -> bool {
    has_op(parent, &["||", "or"]) && operand.kind() == "binary" && has_op(operand, &["&&", "and"])
}

fn has_op(node: Node<'_>, ops: &[&str]) -> bool {
    node.children(&mut node.walk())
        .any(|c| !c.is_named() && ops.contains(&c.kind()))
}

fn arg_list(source: &SourceFile, args: Node<'_>) -> String {
    let raw = text(source, args);
    raw.strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(&raw)
        .to_string()
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    node.utf8_text(source.as_bytes())
        .unwrap_or("")
        .to_string()
}

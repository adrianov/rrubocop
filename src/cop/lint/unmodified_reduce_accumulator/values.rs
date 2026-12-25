use super::*;

/// Variable-ish kinds that name a deterministic value.
pub(super) const VARIABLE_KINDS: [&str; 3] =
    ["instance_variable", "global_variable", "class_variable"];

pub(super) fn args_of(node: Node<'_>) -> Vec<Node<'_>> {
    let args = match node.child_by_field_name("arguments") {
        Some(args) => args,
        // `next`/`break`/`return` wrap args in an unfielded `argument_list`.
        None => return child_argument_list(node),
    };
    let mut cur = args.walk();
    args.named_children(&mut cur).collect()
}

pub(super) fn child_argument_list(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    let Some(args) = node
        .children(&mut cur)
        .find(|c| c.kind() == "argument_list")
    else {
        return Vec::new();
    };
    let mut cur = args.walk();
    args.named_children(&mut cur).collect()
}

/// Index arguments of `acc[k]`: named children minus the `object`/`block`
/// fields.
pub(super) fn index_args(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .enumerate()
        .filter(|(i, c)| c.is_named() && node.field_name_for_child(*i as u32).is_none())
        .map(|(_, c)| c)
        .collect()
}

/// Body statements; heredoc parts collapse onto their beginning statement.
pub(super) fn statements_of(body: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = body.walk();
    body.children(&mut cur)
        .filter(|s| {
            s.kind() != "comment" && s.kind() != "heredoc_body" && s.kind() != "heredoc_end"
        })
        .collect()
}

/// Heredoc returns scan both the beginning and the body sibling.
pub(super) fn scan_roots<'a>(value: Node<'a>) -> Vec<Node<'a>> {
    if value.kind() != "heredoc_beginning" {
        return vec![value];
    }
    let mut parts = vec![value];
    if let Some(next) = value.next_sibling() {
        if next.kind() == "heredoc_body" {
            parts.push(next);
        }
    }
    parts
}

/// Return-value expressions: last statement plus the first argument of every
/// own-block `next`/`break` (nested blocks are skipped).
pub(super) fn return_values<'a>(node: Node<'a>, statements: &[Node<'a>]) -> Vec<Node<'a>> {
    let mut values = Vec::new();
    if let Some(last) = statements.last() {
        values.push(*last);
    }
    let mut next_breaks = Vec::new();
    scan_own(node, &mut |descendant: Node<'_>| {
        if matches!(descendant.kind(), "next" | "break") {
            next_breaks.push(descendant);
        }
    });
    for stmt in next_breaks {
        if let Some(arg) = args_of(stmt).first() {
            values.push(*arg);
        }
    }
    values
}

/// `(VARIABLES $_)` / `$(send _ _)` / `EQUALS_ASSIGNMENTS $_` search.
pub(super) fn assignment_left_value(source: &SourceFile, node: Node<'_>, out: &mut Vec<String>) {
    let left = node.child_by_field_name("left");
    match left.map(|l| l.kind()) {
        Some(kind)
            if kind == "identifier"
                || kind == "constant"
                || VARIABLE_KINDS.contains(&kind) =>
        {
            out.push(
                left.map(|l| node_text(source, l).to_string())
                    .unwrap_or_default(),
            );
        }
        Some("multiple_assignment") | Some("scope_resolution") => {
            out.push(UNDETERMINED.to_string());
        }
        _ => {}
    }
}

pub(super) fn operator_assignment_left_value(source: &SourceFile, node: Node<'_>, out: &mut Vec<String>) {
    if let Some(left) = node.child_by_field_name("left") {
        if left.kind() == "identifier" || VARIABLE_KINDS.contains(&left.kind()) {
            out.push(node_text(source, left).to_string());
        }
    }
}

pub(super) fn expression_values(source: &SourceFile, node: Node<'_>, out: &mut Vec<String>) {
    match node.kind() {
        "identifier" | "instance_variable" | "global_variable" | "class_variable" => {
            out.push(node_text(source, node).to_string());
        }
        "call" | "command" | "command_call" => {
            if args_of(node).is_empty() {
                out.push(UNDETERMINED.to_string());
            }
        }
        "assignment" => assignment_left_value(source, node, out),
        "operator_assignment" => operator_assignment_left_value(source, node, out),
        _ => {}
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        expression_values(source, child, out);
    }
}

pub(super) fn acceptable_return(source: &SourceFile, node: Node<'_>, elem: &str) -> bool {
    let mut values = Vec::new();
    for root in scan_roots(node) {
        expression_values(source, root, &mut values);
    }
    values.is_empty()
        || values.iter().any(|v| v == UNDETERMINED)
        || values.iter().any(|v| v != elem)
}

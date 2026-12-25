use super::*;

pub(super) fn kernel_break_call(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if !BREAK_COMMANDS.contains(&method) {
        return false;
    }
    match call_receiver(node) {
        None => true,
        Some(receiver) => {
            receiver.kind() == "constant" && node_text(source, receiver) == b"Kernel"
        }
    }
}

/// `break_statement?` from the reference.
pub(super) fn breaking_container(source: &SourceFile, node: Node<'_>) -> bool {
    let statements = child_statements(node);
    let Some(stmt) = statements.iter().copied().find(|s| break_statement(source, *s)) else {
        return false;
    };
    let index = statements.iter().position(|s| *s == stmt);
    !preceded_by_continue(source, &statements, index)
}

pub(super) fn breaking_conditional(source: &SourceFile, node: Node<'_>) -> bool {
    let Some((consequence, alternative)) = if_branches(node) else {
        return false;
    };
    match (consequence, alternative) {
        (Some(consequence), Some(alternative)) => {
            break_statement(source, consequence) && break_statement(source, alternative)
        }
        _ => false,
    }
}

pub(super) fn break_statement(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "return" | "break" => true,
        "identifier" => BREAK_COMMANDS.contains(&node_text(source, node)),
        "call" | "command" | "command_call" => kernel_break_call(source, node),
        // Statement containers: first breaking statement, unless a `next` or
        // `redo` appears in an earlier sibling.
        "begin" | "else" | "then" | "do" | "body_statement" | "block_body" => {
            breaking_container(source, node)
        }
        "if" | "elsif" | "if_modifier" => breaking_conditional(source, node),
        "case" | "case_match" => case_breaks(source, node),
        _ => false,
    }
}

/// First-level statement nodes of a container (`begin`, `else`, `then`, `do`).
///
/// The parser wraps a body followed by `rescue`/`ensure` into that clause
/// node, so the container's statement list collapses to the clause itself
/// (opaque to `break_statement?`, like the reference's `rescue` nodes).
pub(super) fn child_statements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    let children: Vec<Node<'_>> = node
        .children(&mut cur)
        .filter(|c| c.kind() != "empty_statement")
        .collect();
    if let Some(clause) = children
        .iter()
        .find(|c| matches!(c.kind(), "ensure" | "rescue"))
    {
        return vec![*clause];
    }
    children
}

/// (consequence, alternative); both absent → the loop exit is conditional.
pub(super) fn if_branches(node: Node<'_>) -> Option<(Option<Node<'_>>, Option<Node<'_>>)> {
    match node.kind() {
        "if" | "elsif" => Some((
            then_first(node.child_by_field_name("consequence")),
            node.child_by_field_name("alternative"),
        )),
        "if_modifier" => Some((node.child_by_field_name("body"), None)),
        _ => None,
    }
}

pub(super) fn then_first(then_node: Option<Node<'_>>) -> Option<Node<'_>> {
    let node = then_node?;
    if node.kind() == "then" {
        let mut cur = node.walk();
        node.named_children(&mut cur).next()
    } else {
        Some(node)
    }
}

fn case_else_breaks(source: &SourceFile, node: Node<'_>) -> bool {
    let else_clause = match node.kind() {
        "case" => node.children(&mut node.walk()).find(|c| c.kind() == "else"),
        "case_match" => node.child_by_field_name("else"),
        _ => None,
    };
    let Some(else_clause) = else_clause else {
        return false;
    };
    break_statement(source, else_clause)
}

pub(super) fn case_breaks(source: &SourceFile, node: Node<'_>) -> bool {
    if !case_else_breaks(source, node) {
        return false;
    }
    let body_kind = if node.kind() == "case" { "when" } else { "in_clause" };
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.kind() == body_kind)
        .all(|clause| match clause.child_by_field_name("body") {
            Some(body) => break_statement(source, body),
            None => false,
        })
}

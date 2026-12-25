//! Break/continue scanning for Lint/UnreachableLoop.

use super::*;

fn kernel_break_call(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if !BREAK_COMMANDS.contains(&method) {
        return false;
    }
    match call_receiver(node) {
        None => true,
        Some(receiver) => receiver.kind() == "constant" && node_text(source, receiver) == b"Kernel",
    }
}

/// `break_statement?` from the reference.
fn breaking_container(source: &SourceFile, node: Node<'_>) -> bool {
    let statements = child_statements(node);
    let Some(stmt) = statements
        .iter()
        .copied()
        .find(|s| break_statement(source, *s))
    else {
        return false;
    };
    let index = statements.iter().position(|s| *s == stmt);
    !preceded_by_continue(source, &statements, index)
}

fn breaking_conditional(source: &SourceFile, node: Node<'_>) -> bool {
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
fn if_branches(node: Node<'_>) -> Option<(Option<Node<'_>>, Option<Node<'_>>)> {
    match node.kind() {
        "if" | "elsif" => Some((
            then_first(node.child_by_field_name("consequence")),
            node.child_by_field_name("alternative"),
        )),
        "if_modifier" => Some((node.child_by_field_name("body"), None)),
        _ => None,
    }
}

fn then_first(then_node: Option<Node<'_>>) -> Option<Node<'_>> {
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

fn case_breaks(source: &SourceFile, node: Node<'_>) -> bool {
    if !case_else_breaks(source, node) {
        return false;
    }
    let body_kind = if node.kind() == "case" {
        "when"
    } else {
        "in_clause"
    };
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.kind() == body_kind)
        .all(|clause| match clause.child_by_field_name("body") {
            Some(body) => break_statement(source, body),
            None => false,
        })
}


/// An earlier sibling makes the loop continue past this exit.
pub(super) fn preceded_by_continue(
    source: &SourceFile,
    statements: &[Node<'_>],
    index: Option<usize>,
) -> bool {
    let Some(index) = index else {
        return false;
    };
    statements[..index].iter().any(|sibling| {
        if LOOP_KINDS.contains(&sibling.kind()) {
            return false;
        }
        // `items.each do … end` is one `call` node with a block field here
        // (the reference sees the same send+block pair via `children.first`).
        if matches!(sibling.kind(), "call" | "command" | "command_call")
            && sibling.child_by_field_name("block").is_some()
            && is_loop_method(source, *sibling)
        {
            return false;
        }
        let mut continue_found = false;
        for_each_descendant(*sibling, |descendant| {
            if matches!(descendant.kind(), "next" | "redo") {
                continue_found = true;
            }
        });
        continue_found
    })
}

/// `break_statement.each_descendant(:or).last&.rhs in CONTINUE_KEYWORDS`.
pub(super) fn conditional_continue(source: &SourceFile, node: Node<'_>) -> bool {
    let last_or = last_or_descendant(source, node);
    last_or
        .and_then(|or| or.child_by_field_name("right"))
        .is_some_and(|rhs| matches!(rhs.kind(), "next" | "redo"))
}

/// Last `||`/`or` node in document order among the descendants.
fn last_or_descendant<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut last: Option<Node<'a>> = None;
    scan_or_descendants(source, node, &mut last);
    last
}

fn scan_or_descendants<'a>(source: &SourceFile, node: Node<'a>, last: &mut Option<Node<'a>>) {
    if node.kind() == "binary" && matches!(binary_operator(source, node), Some(b"||") | Some(b"or"))
    {
        *last = Some(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        scan_or_descendants(source, child, last);
    }
}

//! Last-statement resolution for `AllowedStyle: allowed_in_returns`:
//! reference `find_last_child` semantics over statement lists.

use tree_sitter::Node;

/// 1-based line of the statement's end.
pub(super) fn source_line_of_end(node: Node<'_>) -> usize {
    node.end_position().row + 1
}

/// Named, comment-free statements of a body/then section (a bare expression
/// body is its own single statement).
pub(super) fn statement_list<'a>(body: Node<'a>) -> Vec<Node<'a>> {
    if matches!(body.kind(), "body_statement" | "then") {
        let mut cur = body.walk();
        body.children(&mut cur)
            .filter(|c| c.is_named() && c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

/// Statements preceding a trailing `rescue`/`ensure` node in its parent list.
fn preceding_statements<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    let mut cur = parent.walk();
    parent
        .children(&mut cur)
        .take_while(|c| c.id() != node.id())
        .filter(|c| c.is_named() && c.kind() != "comment")
        .collect()
}

/// Reference `find_last_child(def.body)`: a multi-statement body yields the
/// last statement, a single-statement body one level deeper. A trailing
/// `rescue`/`ensure` recurses into its main body.
pub(super) fn def_last_child(body: Node<'_>) -> Option<Node<'_>> {
    let stmts = statement_list(body);
    let last = match stmts.as_slice() {
        [] => None,
        [only] => find_last_child(*only),
        _ => stmts.last().copied(),
    }?;
    if matches!(last.kind(), "rescue" | "ensure") {
        find_last_child(last)
    } else {
        Some(last)
    }
}

fn find_last_child(node: Node<'_>) -> Option<Node<'_>> {
    match node.kind() {
        "rescue" | "ensure" => {
            let stmts = preceding_statements(node);
            match stmts.as_slice() {
                [] => None,
                [only] => find_last_child(*only),
                _ => stmts.last().copied(),
            }
        }
        _ => {
            let mut cur = node.walk();
            node.named_children(&mut cur).last()
        }
    }
}

/// Parser wraps a multi-statement body in a `begin` node; tree-sitter keeps
/// statements flat in `body_statement`/`then`.
pub(super) fn is_parser_begin(parent: Node<'_>) -> bool {
    parent.kind() == "begin" || {
        matches!(parent.kind(), "body_statement" | "then")
            && statement_list(parent).len() > 1
    }
}

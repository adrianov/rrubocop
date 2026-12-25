use super::*;

/// An earlier sibling makes the loop continue past this exit.
pub(super) fn preceded_by_continue(source: &SourceFile, statements: &[Node<'_>], index: Option<usize>) -> bool {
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
pub(super) fn last_or_descendant<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut last: Option<Node<'a>> = None;
    scan_or_descendants(source, node, &mut last);
    last
}

pub(super) fn scan_or_descendants<'a>(source: &SourceFile, node: Node<'a>, last: &mut Option<Node<'a>>) {
    if node.kind() == "binary"
        && matches!(binary_operator(source, node), Some(b"||") | Some(b"or"))
    {
        *last = Some(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        scan_or_descendants(source, child, last);
    }
}

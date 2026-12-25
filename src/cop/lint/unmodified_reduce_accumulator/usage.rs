use super::*;

/// Descendant scan including `node`, not descending into nested blocks.
pub(super) fn scan_own<'a>(node: Node<'a>, f: &mut impl FnMut(Node<'a>)) {
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        if is_block(child) || matches!(child.kind(), "lambda") {
            continue;
        }
        scan_own(child, f);
    }
}

pub(super) fn bare_identifier<'a>(source: &'a SourceFile, node: Node<'_>, name: &str) -> bool {
    node.kind() == "identifier" && node_text(source, node) == name
}

pub(super) fn binary_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("operator")
        .map(|op| &source.as_bytes()[op.start_byte()..op.end_byte()])
}

/// `lvar_used?(return_value, accum)` — the branches that can match. Note the
/// reference's shorthand branch (`(SHORTHAND (lvasgn x))`, no `...`) never
/// matches a real 3-child `acc += 1` node, so abbreviated assignment is
/// intentionally absent here.
pub(super) fn lvar_used(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    match node.kind() {
        "identifier" => bare_identifier(source, node, name),
        "assignment" => node
            .child_by_field_name("left")
            .is_some_and(|left| bare_identifier(source, left, name)),
        "binary" => {
            node.child_by_field_name("left")
                .is_some_and(|left| bare_identifier(source, left, name))
                && binary_operator(source, node) == Some(b"<<")
        }
        "string" => string_interp_only_var(source, node, name),
        _ => false,
    }
}

pub(super) fn string_interp_only_var(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.kind() == "interpolation")
        .any(|interp| {
            let mut inner = interp.walk();
            let exprs: Vec<Node<'_>> = interp.named_children(&mut inner).collect();
            exprs.len() == 1 && bare_identifier(source, exprs[0], name)
        })
}

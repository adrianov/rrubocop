//! Collect if/case branch bodies for identical head/tail checks.

use tree_sitter::Node;

pub(super) fn if_branches<'a>(node: Node<'a>) -> Vec<Option<Node<'a>>> {
    if node.kind() == "conditional" || is_ternary(node) {
        return ternary_branches(node);
    }
    match (
        node.child_by_field_name("consequence")
            .or_else(|| node.child_by_field_name("body")),
        node.child_by_field_name("alternative"),
    ) {
        (Some(t), Some(e)) => then_else_branches(t, e),
        _ => vec![],
    }
}

fn then_else_branches<'a>(then_b: Node<'a>, else_b: Node<'a>) -> Vec<Option<Node<'a>>> {
    if else_b.kind() == "else" {
        return vec![Some(then_b), Some(else_b)];
    }
    if matches!(else_b.kind(), "if" | "elsif") {
        let mut out = vec![Some(then_b)];
        out.extend(if_branches(else_b));
        return out;
    }
    vec![Some(then_b), Some(else_b)]
}

fn ternary_branches<'a>(node: Node<'a>) -> Vec<Option<Node<'a>>> {
    let then_b = node.child_by_field_name("consequence");
    let else_b = node.child_by_field_name("alternative");
    if then_b.is_some() && else_b.is_some() {
        return vec![then_b, else_b];
    }
    let mut cur = node.walk();
    let named: Vec<_> = node.named_children(&mut cur).collect();
    if named.len() >= 3 {
        vec![Some(named[1]), Some(named[2])]
    } else {
        vec![]
    }
}

fn is_ternary(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && (c.kind() == "?" || c.kind() == ":"))
}

pub(super) fn is_elsif(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "elsif")
}

pub(super) fn case_branches<'a>(node: Node<'a>) -> Vec<Option<Node<'a>>> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    let mut has_else = false;
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "when" => {
                let mut c2 = child.walk();
                out.push(child.named_children(&mut c2).last());
            }
            "else" => {
                has_else = true;
                out.push(Some(child));
            }
            _ => {}
        }
    }
    if has_else {
        out
    } else {
        vec![]
    }
}

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::parse::source::SourceFile;

pub(super) fn detect(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (lhs, op, rhs, then_b, else_b) = branches(source, node)?;
    let pick = preferred(op, source, lhs, rhs, then_b, else_b)?;
    Some(format!(
        "[{}, {}].{pick}",
        node_text(source, unwrap(lhs)),
        node_text(source, unwrap(rhs))
    ))
}

fn unwrap(mut node: Node<'_>) -> Node<'_> {
    loop {
        if !matches!(
            node.kind(),
            "begin" | "parenthesized_statements" | "then" | "else" | "body_statement"
        ) {
            break;
        }
        let mut cur = node.walk();
        let Some(inner) = node.named_children(&mut cur).next() else {
            break;
        };
        node = inner;
    }
    node
}

fn comparison<'a>(
    source: &'a SourceFile,
    cond: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>)> {
    let cond = unwrap(cond);
    if cond.kind() != "binary" {
        return None;
    }
    let op = binary_op(source, cond)?;
    let op_name = match op {
        b">" => ">",
        b">=" => ">=",
        b"<" => "<",
        b"<=" => "<=",
        _ => return None,
    };
    Some((
        cond.child_by_field_name("left")?,
        op_name,
        cond.child_by_field_name("right")?,
    ))
}

fn binary_op<'a>(source: &'a SourceFile, cond: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = cond.walk();
    cond.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn same_expr(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    node_bytes(source, unwrap(a)) == node_bytes(source, unwrap(b))
}

fn branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    if node.kind() == "conditional" {
        return ternary_branches(source, node);
    }
    if_branches(source, node)
}

fn ternary_branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    let (lhs, op, rhs) = comparison(source, node.child_by_field_name("condition")?)?;
    Some((
        lhs,
        op,
        rhs,
        node.child_by_field_name("consequence")?,
        node.child_by_field_name("alternative")?,
    ))
}

fn if_branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    if !matches!(node.kind(), "if" | "unless") {
        return None;
    }
    let alt = node.child_by_field_name("alternative")?;
    if alt.kind() == "elsif" {
        return None;
    }
    let (lhs, op, rhs) = comparison(source, node.child_by_field_name("condition")?)?;
    let cons = node.child_by_field_name("consequence")?;
    let (then_b, else_b) = if node.kind() == "unless" {
        (alt, cons)
    } else {
        (cons, alt)
    };
    Some((lhs, op, rhs, then_b, else_b))
}

fn preferred(
    op: &str,
    source: &SourceFile,
    lhs: Node<'_>,
    rhs: Node<'_>,
    then_b: Node<'_>,
    else_b: Node<'_>,
) -> Option<&'static str> {
    let greater = matches!(op, ">" | ">=");
    let less = matches!(op, "<" | "<=");
    if same_expr(source, lhs, then_b) && same_expr(source, rhs, else_b) {
        return Some(if greater { "max" } else { "min" });
    }
    if same_expr(source, lhs, else_b) && same_expr(source, rhs, then_b) {
        return Some(if less { "max" } else { "min" });
    }
    None
}

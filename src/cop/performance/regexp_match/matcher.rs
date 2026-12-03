//! Recognises the regexp-matching condition forms: `match`, `===`, `=~`, `!~`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

fn unwrap(mut node: Node<'_>) -> Node<'_> {
    while matches!(node.kind(), "begin" | "parenthesized_statements") {
        let mut cur = node.walk();
        node = match node.named_children(&mut cur).next() {
            Some(inner) => inner,
            None => break,
        };
    }
    node
}

fn binary_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

fn match_arg(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "regex" | "string" | "simple_symbol" | "symbol" | "constant"
    )
}

fn match_args(args: &[Node<'_>]) -> bool {
    matches!(args, [a] if match_arg(*a)) || matches!(args, [_, n] if n.kind() == "integer")
}

fn call_form(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let method = call_method_name(source, node);
    if method == Some(b"match") && match_args(&argument_nodes(node)) {
        return Some("match");
    }
    (method == Some(b"===") && call_receiver(node).is_some_and(|r| r.kind() == "regex"))
        .then_some("===")
}

fn operator_form(source: &SourceFile, node: Node<'_>) -> Option<(&'static str, bool)> {
    let op = binary_op(source, node)?;
    if op != b"=~" && op != b"!~" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    (left.kind() != "nil" && right.kind() != "nil").then_some(("=~", op == b"!~"))
}

/// `(current form, negated)` when `node` is a regexp-match expression.
pub fn is_match_expr(source: &SourceFile, node: Node<'_>) -> Option<(&'static str, bool)> {
    let n = unwrap(node);
    match n.kind() {
        "call" | "command" => call_form(source, n).map(|form| (form, false)),
        "binary" => operator_form(source, n),
        _ => None,
    }
}

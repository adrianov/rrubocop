//! Operands of a `<=>` block body: `a.foo <=> b.foo` / `a[key] <=> b[key]`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_receiver, method_node, named_kids, node_bytes, node_text};
use crate::parse::source::SourceFile;

use crate::cop::performance::util::{binary_op, dot};

/// One side of `a.foo <=> b.foo`: variable name, method and argument nodes.
pub struct Side<'a> {
    pub var: String,
    pub method: String,
    pub args: Vec<Node<'a>>,
}

type Parts<'a> = (Node<'a>, String, Vec<Node<'a>>);

fn element_parts<'a>(node: Node<'a>) -> Option<Parts<'a>> {
    let recv = node.child_by_field_name("object")?;
    Some((recv, "[]".to_string(), named_kids(node)[1..].to_vec()))
}

fn call_parts<'a>(source: &SourceFile, node: Node<'a>) -> Option<Parts<'a>> {
    if dot(source, node) != "." {
        return None;
    }
    Some((
        call_receiver(node)?,
        node_text(source, method_node(node)?),
        argument_nodes(node),
    ))
}

fn side<'a>(source: &SourceFile, node: Node<'a>) -> Option<Side<'a>> {
    let (recv, method, args) = match node.kind() {
        "element_reference" => element_parts(node)?,
        "call" => call_parts(source, node)?,
        _ => return None,
    };
    (recv.kind() == "identifier").then(|| Side {
        var: node_text(source, recv),
        method,
        args,
    })
}

fn same_args(source: &SourceFile, a: &[Node<'_>], b: &[Node<'_>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| node_bytes(source, *x) == node_bytes(source, *y))
}

/// Left side of `<=>` when both sides use the block variables the same way.
pub fn left_side<'a>(
    source: &SourceFile,
    body: Node<'a>,
    vars: &(String, String),
) -> Option<Side<'a>> {
    if body.kind() != "binary" || binary_op(source, body) != Some(b"<=>") {
        return None;
    }
    let left = side(source, body.child_by_field_name("left")?)?;
    let right = side(source, body.child_by_field_name("right")?)?;
    let matched = left.var == vars.0 && right.var == vars.1 && left.method == right.method;
    (matched && same_args(source, &left.args, &right.args)).then_some(left)
}

fn plain_key(node: Node<'_>) -> bool {
    match node.kind() {
        "simple_symbol" | "integer" => true,
        "string" | "delimited_symbol" => {
            node.named_child_count() <= 1
                && node.named_child(0).is_none_or(|c| c.kind() == "string_content")
        }
        _ => false,
    }
}

/// Subscript key for `[]` sides: `Some(None)` for plain method calls.
pub fn side_key(source: &SourceFile, side: &Side<'_>) -> Option<Option<String>> {
    match side.args.as_slice() {
        [] if side.method != "[]" => Some(None),
        [key] if side.method == "[]" && plain_key(*key) => Some(Some(node_text(source, *key))),
        _ => None,
    }
}

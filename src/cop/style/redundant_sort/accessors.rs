//! Accessor analysis for Style/RedundantSort: `.first`/`.last`/`.at(n)`/
//! `.slice(n)`/`[n]` readers over a sorter call.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::parse::source::SourceFile;

pub(crate) fn is_call(node: Node<'_>) -> bool {
    node.kind() == "call"
}

pub(crate) fn safe_nav(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| !c.is_named() && c.kind() == "&.")
}

pub(crate) fn arg_int(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    match node.kind() {
        "integer" => literal_int(source, node),
        "unary" => negated_int(source, node),
        _ => None,
    }
}

fn literal_int(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    String::from_utf8_lossy(node_bytes(source, node)).parse().ok()
}

fn negated_int(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    let op = node.child_by_field_name("operator")?;
    if node_bytes(source, op) != b"-" {
        return None;
    }
    let operand = node.child_by_field_name("operand")?;
    if operand.kind() != "integer" {
        return None;
    }
    let v: i64 = String::from_utf8_lossy(node_bytes(source, operand)).parse().ok()?;
    Some(-v)
}

/// Accessor node candidates: `.first`/`.last`/`.at(n)`/`.slice(n)`/`[n]`.
pub(crate) struct Accessor<'a> {
    pub node: Node<'a>,
    pub method: Option<&'a [u8]>,
    pub arg: Option<i64>,
    /// Where the accessor begins: the dot for method calls, `[` for indexing.
    pub selector_start: usize,
}

pub(crate) fn accessor_of<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Accessor<'a>> {
    if node.kind() == "element_reference" {
        return indexing_accessor(source, node);
    }
    method_accessor(source, node)
}

/// `[n]`-style accessor: single index argument on an element reference.
fn indexing_accessor<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Accessor<'a>> {
    let obj = node.child_by_field_name("object")?;
    let args: Vec<Node<'a>> = {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .filter(|c| c.id() != obj.id())
            .collect()
    };
    let [arg] = args.as_slice() else {
        return None;
    };
    Some(Accessor {
        node,
        method: Some(b"[]"),
        arg: arg_int(source, *arg),
        selector_start: bracket_offset(node)?,
    })
}

fn bracket_offset(node: Node<'_>) -> Option<usize> {
    let mut cur = node.walk();
    Some(
        node.children(&mut cur)
            .find(|c| !c.is_named() && c.kind() == "[")?
            .start_byte(),
    )
}

fn method_accessor<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Accessor<'a>> {
    let method = accessor_method(source, node)?;
    let selector = node.child_by_field_name("method")?;
    Some(Accessor {
        node,
        method: Some(method),
        arg: argument_nodes(node).first().and_then(|a| arg_int(source, *a)),
        selector_start: selector.start_byte(),
    })
}

fn accessor_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if !is_call(node) || safe_nav(node) {
        return None;
    }
    let method = call_method_name(source, node)?;
    accessor_shape(source, node, method)?;
    Some(method)
}

/// `first`/`last` take no arguments; `at`/`slice` take exactly one.
fn accessor_shape(_source: &SourceFile, node: Node<'_>, method: &[u8]) -> Option<()> {
    let args = argument_nodes(node);
    match method {
        b"first" | b"last" if args.is_empty() => Some(()),
        b"at" | b"slice" if args.len() == 1 => Some(()),
        _ => None,
    }
}

pub(crate) fn suggestion(
    sorter: &[u8],
    arg: Option<i64>,
    method: Option<&[u8]>,
) -> Option<&'static str> {
    let first = method == Some(b"first") || arg == Some(0);
    let last = method == Some(b"last") || arg == Some(-1);
    if first && !last {
        return min_name(sorter);
    }
    if last && !first {
        return max_name(sorter);
    }
    None
}

fn min_name(sorter: &[u8]) -> Option<&'static str> {
    match sorter {
        b"sort" => Some("min"),
        b"sort_by" => Some("min_by"),
        _ => None,
    }
}

fn max_name(sorter: &[u8]) -> Option<&'static str> {
    match sorter {
        b"sort" => Some("max"),
        b"sort_by" => Some("max_by"),
        _ => None,
    }
}

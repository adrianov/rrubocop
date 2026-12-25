//! Semantic analysis of `reject`/`select` block bodies for HashExcept.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::keys::BodyMatch;

const SUBSET_METHODS: &[&[u8]] = &[b"==", b"!=", b"eql?", b"include?"];
const ACTIVE_SUPPORT_SUBSET_METHODS: &[&[u8]] =
    &[b"==", b"!=", b"eql?", b"include?", b"in?", b"exclude?"];
const FILTER_METHODS: &[&[u8]] = &[b"reject", b"select", b"filter"];

pub(crate) fn is_filter_method(method: &[u8]) -> bool {
    FILTER_METHODS.contains(&method)
}

/// Extract `(lhs, method, rhs)` from a comparison-like body expression.
/// `k == :bar` parses as `binary`; `k.eql?(:bar)` / `arr.include?(k)` as calls.
fn triple<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    match node.kind() {
        "binary" => {
            let left = node.child_by_field_name("left")?;
            let right = node.child_by_field_name("right")?;
            let op = op_bytes(source, node)?;
            Some((left, op, right))
        }
        "call" | "command" | "command_call" => {
            let method = call_method_name(source, node)?;
            let args = argument_nodes(node);
            if args.len() != 1 {
                return None;
            }
            let recv = call_receiver(node)?;
            Some((recv, method, args[0]))
        }
        _ => None,
    }
}

fn op_bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if let Some(op) = node.child_by_field_name("operator") {
        return Some(node_bytes(source, op));
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))
}

/// Reference `extract_body_if_negated`: unwrap `!(...)`.
fn unwrap_negated<'a>(node: Node<'a>) -> (Node<'a>, bool) {
    if matches!(node.kind(), "unary" | "not" | "command_unary") {
        let operand = node
            .child_by_field_name("operand")
            .or_else(|| node.named_child(0));
        if let Some(operand) = operand {
            return (operand, true);
        }
    }
    (node, false)
}

fn supported_method(method: &[u8], config: &CopConfig) -> bool {
    if config.get_bool("ActiveSupportExtensionsEnabled", false) {
        ACTIVE_SUPPORT_SUBSET_METHODS.contains(&method)
    } else {
        SUBSET_METHODS.contains(&method)
    }
}

fn is_lvar(node: Node<'_>) -> bool {
    node.kind() == "identifier"
}

fn is_range(node: Node<'_>) -> bool {
    matches!(node.kind(), "range" | "irange" | "erange")
}

fn bytes_of<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// Reference `range_include?` — ranges never become except/slice keys.
fn range_include(node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    if args.first().is_some_and(|a| is_range(*a)) {
        return true;
    }
    let mut recv = call_receiver(node);
    while let Some(r) = recv {
        if r.kind() == "parenthesized_statements" {
            recv = r.named_child(0);
            continue;
        }
        return is_range(r);
    }
    false
}

/// Reference `using_value_variable?`.
fn uses_value(source: &SourceFile, node: Node<'_>, value: &[u8]) -> bool {
    if let Some(recv) = call_receiver(node) {
        if is_lvar(recv) && bytes_of(source, recv) == value {
            return true;
        }
    }
    argument_nodes(node)
        .first()
        .is_some_and(|a| is_lvar(*a) && bytes_of(source, *a) == value)
}

/// Reference `slices_key?` — include?/exclude?/in? must test the key itself.
fn slices_key(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    key: &[u8],
    value: &[u8],
) -> bool {
    if uses_value(source, node, value) {
        return false;
    }
    let side = if method == b"in?" {
        call_receiver(node)
    } else {
        argument_nodes(node).into_iter().next()
    };
    side.is_some_and(|n| bytes_of(source, n) == key)
}

/// `(lhs, method, rhs, negated)` for the block body, if it fits the pattern.
fn body_form<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    key: &[u8],
    value: &[u8],
    config: &CopConfig,
) -> Option<(Node<'a>, &'a [u8], Node<'a>, bool)> {
    let (body, negated) = unwrap_negated(body);
    let (lhs, method, rhs) = triple(source, body)?;
    if !supported_method(method, config) {
        return None;
    }
    if matches!(method, b"include?" | b"exclude?" | b"in?")
        && (range_include(body) || !slices_key(source, body, method, key, value))
    {
        return None;
    }
    Some((lhs, method, rhs, negated))
}

/// Reference `included?` / `not_included?` for the semantic direction check.
fn included(method: &[u8], negated: bool) -> bool {
    if negated {
        method == b"exclude?"
    } else {
        method == b"include?" || method == b"in?"
    }
}

fn semantically_except(method: &[u8], body_method: &[u8], negated: bool) -> bool {
    if method == b"reject" {
        body_method == b"==" || body_method == b"eql?" || included(body_method, negated)
    } else {
        // Reference `not_included?(body, negated)` = `included?(body, !negated)`.
        body_method == b"!=" || included(body_method, !negated)
    }
}

/// The block body must both fit the shape and be semantically except-like
/// (`flip` inverts the direction for the HashSlice twin cop).
pub(crate) fn matching_body<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    key: &[u8],
    value: &[u8],
    method: &[u8],
    flip: bool,
    config: &CopConfig,
) -> Option<BodyMatch<'a>> {
    let (lhs, body_method, rhs, negated) = body_form(source, body, key, value, config)?;
    let semantic = if flip {
        !semantically_except(method, body_method, negated)
    } else {
        semantically_except(method, body_method, negated)
    };
    if !semantic {
        return None;
    }
    Some(BodyMatch { lhs, rhs, method: body_method })
}


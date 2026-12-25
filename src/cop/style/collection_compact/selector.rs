//! Pattern matching for Style/CollectionCompact offense shapes.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, node_text};
use crate::parse::source::SourceFile;

const REJECT_METHODS: &[&[u8]] = &[b"reject", b"reject!"];
const SELECT_METHODS: &[&[u8]] = &[b"select", b"select!", b"filter", b"filter!"];

/// Returns the byte range of the offending expression, if the call matches
/// one of the nil-rejection / negated-nil-selection shapes.
pub(crate) fn offense_range(
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
) -> Option<(usize, usize)> {
    let start = selector_start(node);
    let end = node.end_byte();
    if name == b"grep_v" {
        return is_nil_grep(source, node).then_some((start, end));
    }
    if REJECT_METHODS.contains(&name) && matches_block_pass(source, node) {
        return Some((start, end));
    }
    block_offense(source, node, name, start)
}

fn selector_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method").unwrap_or(node).start_byte()
}

/// `grep_v(nil)` or `grep_v(<Something>NilClass)`.
fn is_nil_grep(source: &SourceFile, node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    args.len() == 1
        && matches!(args[0].kind(), "nil" | "constant" | "scope_resolution")
        && {
            let text = node_text(source, args[0]);
            text == "nil" || text.ends_with("NilClass")
        }
}

/// `reject(&:nil?)` with a block-pass symbol.
fn matches_block_pass(source: &SourceFile, node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    if args.len() != 1 || args[0].kind() != "block_argument" {
        return false;
    }
    let mut cur = args[0].walk();
    args[0]
        .children(&mut cur)
        .find(|c| c.is_named())
        .is_some_and(|inner| {
            let bytes = node_bytes(source, inner);
            bytes == b"nil?" || bytes == b":nil?"
        })
}

/// Block form: `reject { |x| x.nil? }` / `select { |x| !x.nil? }`.
fn block_offense(
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    start: usize,
) -> Option<(usize, usize)> {
    let block = node
        .child_by_field_name("block")
        .filter(|b| matches!(b.kind(), "block" | "do_block"))?;
    let (params, body) = block_parts(block)?;
    let last_name = node_text(source, *params.last()?);
    nil_shape_matches(source, body, name, &last_name).then_some((start, block.end_byte()))
}

/// Whether the block body is the nil-shape the method name implies.
fn nil_shape_matches(
    source: &SourceFile,
    body: Node<'_>,
    name: &[u8],
    last_name: &str,
) -> bool {
    if REJECT_METHODS.contains(&name) {
        return is_nil_check(source, body, last_name);
    }
    SELECT_METHODS.contains(&name) && is_negated_nil_check(source, body, last_name)
}

/// Collects block parameters and the single body expression.
fn block_parts(block: Node<'_>) -> Option<(Vec<Node<'_>>, Node<'_>)> {
    let params = block
        .child_by_field_name("parameters")
        .map(|p| {
            let mut cur = p.walk();
            p.children(&mut cur)
                .filter(|c| c.is_named())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let body = block.child_by_field_name("body")?;
    let expr = single_expression(body)?;
    Some((params, expr))
}

/// Unwrap block_body / body_statement containers to the single expression.
fn single_expression(body: Node<'_>) -> Option<Node<'_>> {
    let mut expr = body;
    while matches!(expr.kind(), "block_body" | "body_statement") {
        let named: Vec<Node<'_>> = {
            let mut cur = expr.walk();
            expr.children(&mut cur).filter(|c| c.is_named()).collect()
        };
        if named.len() != 1 {
            return None;
        }
        expr = named[0];
    }
    Some(expr)
}

/// body is `x.nil?` — receiver identifier matching the block param name.
fn is_nil_check(source: &SourceFile, body: Node<'_>, name: &str) -> bool {
    body.kind() == "call"
        && call_method_name(source, body) == Some(b"nil?")
        && body
            .child_by_field_name("receiver")
            .is_some_and(|recv| matches_param(source, recv, name))
}

/// body is `!x.nil?`
fn is_negated_nil_check(source: &SourceFile, body: Node<'_>, name: &str) -> bool {
    body.kind() == "unary" && {
        let mut cur = body.walk();
        body.children(&mut cur)
            .find(|c| c.is_named())
            .is_some_and(|operand| is_nil_check(source, operand, name))
    }
}

fn matches_param(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == name.as_bytes()
}

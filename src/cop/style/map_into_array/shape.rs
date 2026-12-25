//! `each`-with-push shape detection for Style/MapIntoArray: the each call,
//! its sole push statement, and the trailing `dest` read.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, named_kids, node_bytes};
use crate::parse::source::SourceFile;

pub(super) const PUSH_METHODS: &[&[u8]] = &[b"<<", b"push", b"append"];

pub(super) fn call_recv<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("receiver")
}

/// `(dest << arg)` binary or `dest.push(arg)` call — sole body statement.
pub(super) fn push_stmt<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let body = block.child_by_field_name("body")?;
    let stmts: Vec<_> = named_kids(body)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect();
    let &[stmt] = stmts.as_slice() else {
        return None;
    };
    let (dest, arg) = push_parts(source, stmt)?;
    (dest.kind() == "identifier").then_some((stmt, dest, arg))
}

/// `(dest << arg)` binary or `dest.push(arg)` call.
fn push_parts<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if stmt.kind() == "binary" {
        return binary_push(source, stmt);
    }
    if matches!(stmt.kind(), "call" | "command" | "command_call") {
        return call_push(source, stmt);
    }
    None
}

/// `(dest << arg)` — operator must be a push method.
fn binary_push<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let op = stmt.child_by_field_name("operator")?;
    if !PUSH_METHODS.contains(&node_bytes(source, op)) {
        return None;
    }
    Some((
        stmt.child_by_field_name("left")?,
        stmt.child_by_field_name("right")?,
    ))
}

/// `dest.push(arg)` / `dest.append(arg)` — exactly one argument.
fn call_push<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let method = call_method_name(source, stmt)?;
    if !PUSH_METHODS.contains(&method) || argument_nodes(stmt).len() != 1 {
        return None;
    }
    Some((call_recv(stmt)?, argument_nodes(stmt)[0]))
}

/// `(send recv :each)` — receiver present (not `nil`/`self`), no arguments.
pub(super) fn each_call<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let parent = block.parent()?;
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if call_method_name(source, parent)? != b"each" {
        return None;
    }
    let recv = call_recv(parent)?;
    if matches!(recv.kind(), "nil" | "self") || node_bytes(source, recv) == b"self" {
        return None;
    }
    if !argument_nodes(parent).is_empty() {
        return None;
    }
    Some(parent)
}

pub(super) fn suitable_arg(node: Node<'_>) -> bool {
    !matches!(
        node.kind(),
        "splat_argument" | "block_argument" | "forwarded_arguments" | "forwarded_restarg"
    )
}

/// Reference `return_value_used?` — corrections only in void contexts.
pub(super) fn return_value_used(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match parent.kind() {
        "program" | "begin_block" | "parenthesized_statements" => {
            let sibs = named_kids(parent);
            if sibs.last().is_some_and(|l| l.id() == node.id()) {
                return_value_used(parent)
            } else {
                false
            }
        }
        "block_body" | "block" | "do_block" | "lambda" => false,
        "body_statement" => !parent
            .parent()
            .is_some_and(|p| matches!(p.kind(), "class" | "module" | "method")),
        _ => true,
    }
}

/// A bare read of `dest` directly after the each (identifier, same name).
pub(super) fn trailing_read<'a>(source: &'a SourceFile, each: Node<'a>, dest: &[u8]) -> Option<Node<'a>> {
    let sibs = named_kids(each.parent()?);
    let idx = sibs.iter().position(|s| s.id() == each.id())?;
    next_non_comment(&sibs[idx + 1..]).filter(|s| {
        s.kind() == "identifier" && node_bytes(source, *s) == dest
    })
}

/// First sibling after the skipped comments.
fn next_non_comment<'a>(sibs: &[Node<'a>]) -> Option<Node<'a>> {
    sibs.iter().find(|s| s.kind() != "comment").copied()
}

/// Node's byte span extended to whole source lines.
pub(super) fn line_range(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut start = node.start_byte();
    while start > 0 && bytes[start - 1] != b'\n' {
        start -= 1;
    }
    let mut end = node.end_byte();
    while end < bytes.len() && bytes[end] != b'\n' {
        end += 1;
    }
    (start, end)
}

//! Match RuboCop TravelAround: travel/`run` inside `around` / `around(:each)`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{block_body, call_block, group_stmts};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, call_safe_navigation, has_numblock_param,
    node_bytes,
};
use crate::parse::source::SourceFile;

pub(super) const TRAVEL: &[&[u8]] = &[b"freeze_time", b"travel", b"travel_to"];

fn parser_block(source: &SourceFile, block: Node<'_>) -> bool {
    !has_numblock_param(source, block) && !uses_implicit_it(source, block)
}

fn uses_implicit_it(source: &SourceFile, block: Node<'_>) -> bool {
    if block.child_by_field_name("parameters").is_some() {
        return false;
    }
    let Some(body) = block_body(block) else {
        return false;
    };
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        if node.kind() == "identifier" && node_bytes(source, node) == b"it" {
            return true;
        }
        if matches!(node.kind(), "block" | "do_block" | "lambda") {
            continue;
        }
        let mut cur = node.walk();
        stack.extend(node.children(&mut cur));
    }
    false
}

fn sym_each(source: &SourceFile, arg: Node<'_>) -> bool {
    if !matches!(arg.kind(), "simple_symbol" | "symbol" | "delimited_symbol") {
        return false;
    }
    let b = node_bytes(source, arg);
    let name = b.strip_prefix(b":").unwrap_or(b);
    let name = name
        .strip_prefix(b"\"")
        .and_then(|s| s.strip_suffix(b"\""))
        .unwrap_or(name);
    name == b"each"
}

fn around_each(source: &SourceFile, call: Node<'_>) -> bool {
    if call_method_name(source, call) != Some(b"around") || call_safe_navigation(call) {
        return false;
    }
    match argument_nodes(call).as_slice() {
        [] => true,
        [arg] => sym_each(source, *arg),
        _ => false,
    }
}

pub(super) fn surrounding_around<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "block" | "do_block") && parser_block(source, cur) {
            if let Some(call) = cur.parent().filter(|c| around_each(source, *c)) {
                return Some(call);
            }
        }
        p = cur.parent();
    }
    None
}

fn run_stmt(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "identifier" {
        return node_bytes(source, node) == b"run";
    }
    !call_safe_navigation(node) && call_method_name(source, node) == Some(b"run")
}

fn single_run<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let stmts = group_stmts(block_body(block)?);
    (stmts.len() == 1 && run_stmt(source, stmts[0])).then_some(stmts[0])
}

pub(super) fn block_pass_lvar<'a>(call: Node<'a>) -> Option<Node<'a>> {
    if call_safe_navigation(call) {
        return None;
    }
    let args = argument_nodes(call);
    if args.len() != 1 || args[0].kind() != "block_argument" {
        return None;
    }
    let mut cur = args[0].walk();
    args[0]
        .named_children(&mut cur)
        .find(|c| c.kind() == "identifier")
}

pub(super) fn travel_block<'a>(
    source: &SourceFile,
    call: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    if call_receiver(call).is_some() {
        return None;
    }
    let block = call_block(call).filter(|b| parser_block(source, *b))?;
    let run = single_run(source, block)?;
    let around = surrounding_around(source, call)?;
    Some((block, run, around))
}

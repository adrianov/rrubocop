//! `File.open(...).read` shape detection for FileRead.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes,
};
use crate::parse::source::SourceFile;

const READ_MODES: &[&[u8]] = &[b"r", b"rt", b"rb", b"r+", b"r+t", b"r+b"];

pub fn open_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"open") {
        return None;
    }
    let recv = call_receiver(node)?;
    is_const_named(source, recv, b"File").then_some(recv)
}

fn string_bytes(bytes: &[u8]) -> &[u8] {
    let bytes = bytes.strip_prefix(b"'").unwrap_or(bytes);
    let bytes = bytes.strip_prefix(b"\"").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"'").unwrap_or(bytes);
    bytes.strip_suffix(b"\"").unwrap_or(bytes)
}

/// Read-mode bytes of a string argument, or None when not a read mode.
fn read_mode_bytes<'a>(source: &'a SourceFile, arg: Node<'a>) -> Option<&'a [u8]> {
    let bytes = string_bytes(node_bytes(source, arg));
    READ_MODES.iter().any(|m| *m == bytes).then_some(bytes)
}

/// Mode arg after the filename: default `r`; `None` = mode present but not a
/// read mode (whole pattern fails), or a stray non-mode argument.
pub fn mode_argument<'a>(source: &'a SourceFile, args: &[Node<'a>]) -> Option<&'a [u8]> {
    let mut mode: Option<&'a [u8]> = None;
    for arg in &args[1..] {
        if arg.kind() == "block_argument" {
            continue;
        }
        if mode.is_none() && arg.kind() == "string" {
            mode = Some(read_mode_bytes(source, *arg)?);
        } else {
            return None;
        }
    }
    Some(mode.unwrap_or(b"r"))
}

/// The `&:read` block-pass child, if any.
fn block_pass_named(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    let Some(args) = node.child_by_field_name("arguments") else {
        return false;
    };
    let mut cur = args.walk();
    args.children(&mut cur).any(|c| block_arg_symbol(source, c, name))
}

fn block_arg_symbol(source: &SourceFile, c: Node<'_>, name: &[u8]) -> bool {
    if c.kind() != "block_argument" {
        return false;
    }
    let mut inner = c.walk();
    c.children(&mut inner).any(|s| {
        matches!(s.kind(), "simple_symbol" | "symbol")
            && node_bytes(source, s).strip_prefix(b":").unwrap_or(node_bytes(source, s)) == name
    })
}

/// Reference `read_node?`: block-pass form, a `{|f| f.read}` block field,
/// or a `.read` call parent.
pub fn read_node<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if block_pass_named(source, node, b"read") {
        return Some(node);
    }
    if node
        .child_by_field_name("block")
        .is_some_and(|b| block_reads(source, b))
    {
        return Some(node);
    }
    let parent = node.parent()?;
    match parent.kind() {
        "call" | "command" | "command_call" => (call_method_name(source, parent)
            == Some(b"read")
            && argument_nodes(parent).is_empty())
        .then_some(parent),
        _ => None,
    }
}

/// The block's body statements (`block_body` for `{}`, `body_statement` for do..end).
pub fn body_statements<'a>(block: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = block.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut cur = body.walk();
    body.named_children(&mut cur).collect()
}

/// The block's lone identifier parameter name, or None.
fn single_param<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let mut names = params
        .named_children(&mut cur)
        .filter(|c| c.kind() == "identifier")
        .map(|c| node_bytes(source, c));
    let first = names.next()?;
    (names.next().is_none()).then_some(first)
}

/// Reference `block_read?`: single param, body is `param.read` with no args.
fn block_reads(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(name) = single_param(source, block) else {
        return false;
    };
    let stmts = body_statements(block);
    let Some(call) = stmts.first().copied() else {
        return false;
    };
    if call_method_name(source, call) != Some(b"read") || !argument_nodes(call).is_empty() {
        return false;
    }
    call_receiver(call)
        .is_some_and(|recv| recv.kind() == "identifier" && node_bytes(source, recv) == name)
}

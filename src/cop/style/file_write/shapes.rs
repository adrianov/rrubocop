//! `File.open(...).write(...)` shape detection for FileWrite.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_bytes,
};
use crate::parse::source::SourceFile;

const WRITE_MODES: &[&[u8]] = &[b"w", b"wt", b"wb", b"w+", b"w+t", b"w+b"];

pub fn open_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"open") {
        return None;
    }
    let recv = call_receiver(node)?;
    is_const_named(source, recv, b"File").then_some(recv)
}

pub fn mode_bytes<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let bytes = node_bytes(source, node);
    let bytes = bytes.strip_prefix(b"'").unwrap_or(bytes);
    let bytes = bytes.strip_prefix(b"\"").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"'").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"\"").unwrap_or(bytes);
    WRITE_MODES.iter().any(|m| *m == bytes).then_some(bytes)
}

/// `.write(content)` parent call with a single non-splat argument.
pub fn parent_write<'a>(source: &'a SourceFile, parent: Node<'a>) -> Option<Node<'a>> {
    if !matches!(parent.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if call_method_name(source, parent) != Some(b"write") {
        return None;
    }
    let args = argument_nodes(parent);
    if args.len() != 1 || args[0].kind() == "splat_argument" {
        return None;
    }
    Some(args[0])
}

/// The block's lone identifier parameter name, or None.
fn block_param_name<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let mut names = params
        .named_children(&mut cur)
        .filter(|a| a.kind() == "identifier")
        .map(|a| node_bytes(source, a));
    let first = names.next()?;
    (names.next().is_none()).then_some(first)
}

/// The block's single `recv.write(content)` statement, or None.
fn content_call<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let stmts = body_statements(block);
    if stmts.len() != 1 {
        return None;
    }
    let call = stmts[0];
    if !matches!(call.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if call_method_name(source, call) != Some(b"write") {
        return None;
    }
    let recv = call_receiver(call)?;
    (recv.kind() == "identifier").then_some(recv).map(|recv| (recv, call))
}

/// `File.open(f, 'w') { |f| f.write(content) }` block form.
pub fn block_write<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let (recv, call) = content_call(source, block)?;
    if node_bytes(source, recv) != block_param_name(source, block)? {
        return None;
    }
    let args = argument_nodes(call);
    (args.len() == 1 && args[0].kind() != "splat_argument").then(|| (call, args[0]))
}

/// The block's body statements (`block_body` for `{}`, `body_statement` for do..end).
pub fn body_statements<'a>(block: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = block.child_by_field_name("body") else {
        return Vec::new();
    };
    let mut cur = body.walk();
    body.named_children(&mut cur).collect()
}

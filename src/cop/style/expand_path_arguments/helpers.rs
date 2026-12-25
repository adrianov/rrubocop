//! Call-shape detection and path arithmetic for ExpandPathArguments.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub fn is_const(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
        && (node_bytes(source, node) == name
            || (node.kind() == "scope_resolution"
                && node
                    .child_by_field_name("name")
                    .is_some_and(|n| node_bytes(source, n) == name)))
}

/// First argument of a call-like node.
fn first_arg(node: Node<'_>) -> Option<Node<'_>> {
    argument_nodes(node).into_iter().next()
}

/// (current_path, default_dir) for `File.expand_path(x, y)`.
pub fn file_expand_path<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, node)? != b"expand_path" {
        return None;
    }
    let recv = call_receiver(node)?;
    if !is_const(source, recv, b"File") {
        return None;
    }
    let args = argument_nodes(node);
    (args.len() == 2).then(|| (args[0], args[1]))
}

/// `Pathname(x).parent.expand_path` — returns the `x` node.
pub fn pathname_parent<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node)? != b"expand_path" {
        return None;
    }
    let parent_call = call_receiver(node)?;
    if call_method_name(source, parent_call)? != b"parent" {
        return None;
    }
    let pathname_call = call_receiver(parent_call)?;
    if call_method_name(source, pathname_call)? != b"Pathname" {
        return None;
    }
    if call_receiver(pathname_call).is_some() {
        return None;
    }
    first_arg(pathname_call)
}

/// `Pathname.new(x).parent.expand_path` — returns the `x` node.
pub fn pathname_new_parent<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node)? != b"expand_path" {
        return None;
    }
    let parent_call = call_receiver(node)?;
    if call_method_name(source, parent_call)? != b"parent" {
        return None;
    }
    let new_call = call_receiver(parent_call)?;
    if call_method_name(source, new_call)? != b"new" {
        return None;
    }
    let recv = call_receiver(new_call)?;
    if !is_const(source, recv, b"Pathname") {
        return None;
    }
    first_arg(new_call)
}

pub fn strip_quotes(text: &str) -> &str {
    text.strip_prefix(['\'', '"'])
        .and_then(|t| t.strip_suffix(['\'', '"']))
        .unwrap_or(text)
}

pub fn depth(path: &str) -> usize {
    path.split('/').filter(|p| *p != ".").count()
}

pub fn parent_path(path: &str) -> String {
    let mut parts: Vec<&str> = path.split('/').filter(|p| *p != ".").collect();
    if let Some(idx) = parts.iter().position(|p| *p == "..") {
        parts.remove(idx);
    }
    parts.join("/")
}

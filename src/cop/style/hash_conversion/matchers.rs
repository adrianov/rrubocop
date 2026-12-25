//! `Hash[...]` shape matchers for Style/HashConversion.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_named};
use crate::parse::source::SourceFile;

/// `Hash[...]` — element-reference or call form with a `Hash` constant receiver.
pub(super) fn hash_bracket<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let recv = bracket_receiver(source, node)?;
    if !is_root_hash_const(source, recv) {
        return None;
    }
    Some(bracket_args(node))
}

/// The `Hash` receiver of a `Hash[...]` form.
fn bracket_receiver<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "element_reference" => node.child_by_field_name("object"),
        "call" | "command" | "command_call" if call_method_name(source, node) == Some(b"[]") => {
            call_receiver(node)
        }
        _ => None,
    }
}

/// Bracketed list: element-reference siblings minus the object, or arguments.
fn bracket_args<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    if node.kind() != "element_reference" {
        return argument_nodes(node);
    }
    // The bracketed list is not a named field; take the object's siblings.
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .skip(1)
        .filter(|n| !matches!(n.kind(), "comment"))
        .collect()
}

/// `Hash[a.zip]` — bare `zip` call.
pub(super) fn bare_zip(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "call" | "command")
        && call_method_name(source, node) == Some(b"zip")
        && argument_nodes(node).is_empty()
}

pub(super) fn has_parens(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| !c.is_named() && c.kind() == "(")
}

/// Parenthesize `.to_h` receivers that would parse differently without them.
pub(super) fn needs_parens(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "call" | "command" | "command_call" => {
            if call_method_name(source, node) == Some(b"[]") {
                return false;
            }
            !argument_nodes(node).is_empty() && !has_parens(node)
        }
        "binary" => is_operator_keyword(source, node),
        _ => false,
    }
}

fn is_operator_keyword(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| {
        !c.is_named() && matches!(node_bytes_kind(source, c), b"and" | b"or")
    })
}

fn node_bytes_kind<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// Mirrors `ignore_node` + `part_of_ignored_node?`: the MSG_TO_H branch ignores
/// the whole `Hash[...]` subtree, so nested `Hash[]` calls stay quiet.
pub(super) fn inside_ignored_subtree(source: &SourceFile, node: Node<'_>) -> bool {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if is_ignored_hash_to_h(source, p) {
            return true;
        }
        parent = p.parent();
    }
    false
}

fn is_ignored_hash_to_h(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(args) = hash_bracket(source, node) else {
        return false;
    };
    args.len() == 1
        && args[0].kind() != "hash"
        && args[0].kind() != "splat_argument"
        && !bare_zip(source, args[0])
}

/// RuboCop `(const {nil? cbase} :Hash)` — bare `Hash` or `::Hash` only.
fn is_root_hash_const(source: &SourceFile, node: Node<'_>) -> bool {
    if !is_const_named(source, node, b"Hash") {
        return false;
    }
    if node.kind() != "scope_resolution" {
        return true;
    }
    node.child_by_field_name("scope").is_none()
}

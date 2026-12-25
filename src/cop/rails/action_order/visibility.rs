//! Visibility detection and hit-range helpers for Rails/ActionOrder.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::parse::source::SourceFile;

pub(super) const VISIBILITIES: &[&[u8]] = &[b"private", b"protected", b"public"];

pub(super) fn is_visibility_word(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && VISIBILITIES.contains(&node_bytes(source, node))
}

pub(super) fn visibility_word(bytes: &[u8]) -> &'static [u8] {
    if bytes == b"private" {
        b"private"
    } else if bytes == b"protected" {
        b"protected"
    } else {
        b"public"
    }
}

pub(super) fn visibility_of(source: &SourceFile, def: Node<'_>) -> &'static [u8] {
    if let Some(v) = inline_visibility(source, def) {
        return v;
    }
    let siblings = left_siblings(def);
    if let Some(v) = symbol_visibility(source, def, &siblings) {
        return v;
    }
    block_visibility(source, &siblings)
}

/// Inline form: `private def foo`.
fn inline_visibility(source: &SourceFile, def: Node<'_>) -> Option<&'static [u8]> {
    let parent = def.parent()?;
    if parent.kind() != "call" || parent.child_by_field_name("receiver").is_some() {
        return None;
    }
    Some(visibility_word(call_method_name(source, parent).unwrap_or(b"")))
}

/// Inline form: `private :foo` listed after the def.
fn symbol_visibility(
    source: &SourceFile,
    def: Node<'_>,
    siblings: &[Node<'_>],
) -> Option<&'static [u8]> {
    let name = super::def_name(source, def)?;
    siblings
        .iter()
        .rev()
        .find_map(|sibling| symbol_visibility_at(source, *sibling, name))
}

fn symbol_visibility_at(
    source: &SourceFile,
    sibling: Node<'_>,
    name: &[u8],
) -> Option<&'static [u8]> {
    if sibling.kind() != "call" || sibling.child_by_field_name("receiver").is_some() {
        return None;
    }
    let method = call_method_name(source, sibling)?;
    if !matches!(method, b"private" | b"protected" | b"public") {
        return None;
    }
    let sym_arg = sibling
        .child_by_field_name("arguments")
        .and_then(|args| args.named_child(0))?;
    (node_bytes(source, sym_arg) == name).then(|| visibility_word(method))
}

/// Block form: nearest preceding bare `private` / `protected` / `public`.
fn block_visibility(source: &SourceFile, siblings: &[Node<'_>]) -> &'static [u8] {
    siblings
        .iter()
        .rev()
        .find(|s| super::is_visibility_word(source, **s))
        .map(|s| visibility_word(node_bytes(source, *s)))
        .unwrap_or(b"public")
}

pub(super) fn left_siblings(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..parent.child_count() {
        let Some(child) = parent.child(i as u32) else {
            continue;
        };
        if child.id() == node.id() {
            break;
        }
        if child.is_named() {
            out.push(child);
        }
    }
    out
}

//! Method visibility detection around a `def`, mirroring RuboCop's VisibilityHelp.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::parse::source::SourceFile;

const VISIBILITIES: [&str; 3] = ["private", "protected", "public"];

/// Visibility of a `method` node, mirroring RuboCop's VisibilityHelp.
pub(super) fn node_visibility<'a>(source: &'a SourceFile, def: Node<'a>) -> &'static str {
    if let Some(vis) = inline_visibility(source, def) {
        return vis;
    }
    if let Some(vis) = sibling_name_visibility(source, def) {
        return vis;
    }
    block_visibility(source, def).unwrap_or("public")
}

fn visibility_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'static str> {
    let name = std::str::from_utf8(call_method_name(source, node)?).ok()?;
    VISIBILITIES.iter().find(|v| **v == name).copied()
}

/// `private def helper_action` — the def is an argument of a visibility call.
fn inline_visibility<'a>(source: &'a SourceFile, def: Node<'a>) -> Option<&'static str> {
    let parent = def.parent()?;
    if parent.kind() != "call" {
        return None;
    }
    visibility_method(source, parent)
}

/// The visibility of a trailing `private :def_name`-style sibling, if any.
fn sibling_visibility_method<'a>(
    source: &'a SourceFile,
    sibling: Node<'a>,
    def_name: &str,
) -> Option<&'static str> {
    if !matches!(sibling.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let vis = visibility_method(source, sibling)?;
    let args = argument_nodes(sibling);
    if args.len() != 1 || args[0].kind() != "simple_symbol" {
        return None;
    }
    let name = node_bytes(source, args[0]).strip_prefix(b":")?;
    (name == def_name.as_bytes()).then_some(vis)
}

/// Body siblings after `def`, in source order.
fn siblings_after<'a>(def: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = def.parent() else {
        return Vec::new();
    };
    let mut cur = body.walk();
    body.children(&mut cur)
        .skip_while(|s| s.id() != def.id())
        .skip(1)
        .collect()
}

/// `def foo; end` + later `private :foo` in the same body.
fn sibling_name_visibility<'a>(source: &'a SourceFile, def: Node<'a>) -> Option<&'static str> {
    let def_name = std::str::from_utf8(call_method_name(source, def)?).ok()?;
    siblings_after(def)
        .iter()
        .rev()
        .find_map(|sibling| sibling_visibility_method(source, *sibling, def_name))
}

/// Trailing `private`-style bare identifier before the def, if any.
fn preceding_visibility<'a>(source: &'a SourceFile, sibling: Node<'a>) -> Option<&'static str> {
    if sibling.kind() != "identifier" {
        return None;
    }
    let text = std::str::from_utf8(node_bytes(source, sibling)).ok()?;
    VISIBILITIES.iter().find(|v| **v == text).copied()
}

/// A bare `private` line before the def in the same body.
fn block_visibility<'a>(source: &'a SourceFile, def: Node<'a>) -> Option<&'static str> {
    let body = def.parent()?;
    let mut cur = body.walk();
    let before: Vec<Node<'a>> = body
        .children(&mut cur)
        .take_while(|s| s.id() != def.id())
        .collect();
    before
        .iter()
        .rev()
        .find_map(|sibling| preceding_visibility(source, *sibling))
}

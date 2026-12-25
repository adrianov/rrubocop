//! Shared shape matchers for Style/HashTransformValues.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, is_const_named, named_kids};
use crate::parse::source::SourceFile;

/// Captured shape of a match: transformed arg name + both body expressions.
pub(super) struct Captures<'a> {
    pub transformed: String,
    pub transforming: Node<'a>,
    pub unchanged: Node<'a>,
}

pub(super) fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

pub(super) fn bytes_of<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

/// Reference `array_receiver?` — receivers that are plain enumerables.
pub(super) fn array_receiver(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "array" => true,
        "call" | "command" | "command_call" => matches!(
            call_method_name(source, node).unwrap_or(b""),
            b"each_with_index" | b"with_index" | b"zip"
        ),
        _ => false,
    }
}

pub(super) fn plain_params<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<Vec<Node<'a>>> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let args: Vec<Node<'_>> = params
        .named_children(&mut cur)
        .filter(|a| a.kind() == "identifier")
        .collect();
    if args.len() != 2 || args.iter().any(|a| bytes_of(source, *a).is_empty()) {
        return None;
    }
    Some(args)
}

/// The single body statement of a block (`block_body`/`body_statement` wrapper).
pub(super) fn block_body(block: Node<'_>) -> Option<Node<'_>> {
    let wrapper = block.child_by_field_name("body")?;
    let mut cur = wrapper.walk();
    let stmts: Vec<Node<'_>> = wrapper.named_children(&mut cur).collect();
    if stmts.len() != 1 {
        return None;
    }
    Some(stmts[0])
}

/// The block node is a field of its call; the call is the parent.
pub(super) fn block_call<'a>(block: Node<'a>) -> Option<Node<'a>> {
    block
        .parent()
        .filter(|c| matches!(c.kind(), "call" | "command" | "command_call"))
}

/// `h[k] = v` — assignment with an element-reference LHS on `h`.
pub(super) fn keyed_assignment<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    memo: &[u8],
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    if !matches!(body.kind(), "assignment" | "command_assignment") {
        return None;
    }
    let left = body.child_by_field_name("left")?;
    let object = keyed_object(source, left, memo)?;
    let index = element_ref_args(left).first().copied()?;
    let right = body.child_by_field_name("right")?;
    Some((index, right, object))
}

/// Element-reference LHS on the memo identifier; returns the memo node.
fn keyed_object<'a>(source: &'a SourceFile, left: Node<'a>, memo: &[u8]) -> Option<Node<'a>> {
    if left.kind() != "element_reference" {
        return None;
    }
    let object = left.child_by_field_name("object")?;
    (object.kind() == "identifier" && bytes_of(source, object) == memo).then_some(object)
}

/// Bracketed arguments of an `element_reference` (the list is not a named field).
pub(super) fn element_ref_args<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .skip(1)
        .filter(|n| !matches!(n.kind(), "block" | "do_block" | "comment"))
        .collect()
}

pub(super) fn lvar_named(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    node.kind() == "identifier" && bytes_of(source, node) == name
}

pub(super) fn contains_lvar_named(source: &SourceFile, root: Node<'_>, name: &[u8]) -> bool {
    let mut found = false;
    walk_descendants(root, &mut |n| {
        if !found && lvar_named(source, n, name) {
            found = true;
        }
    });
    found
}

pub(super) fn walk_descendants(node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        f(child);
        walk_descendants(child, f);
    }
}

/// RuboCop `(const {nil? cbase} :Hash)` — bare `Hash` or `::Hash` only.
pub(super) fn is_hash_const(source: &SourceFile, node: Node<'_>) -> bool {
    is_const_named(source, node, b"Hash")
        && (node.kind() != "scope_resolution"
            || node.child_by_field_name("scope").is_none())
}

/// `[k, expr(v)]` array body → captures (reference extract_captures for values).
pub(super) fn captures_from_pair<'a>(
    source: &'a SourceFile,
    key_arg: Node<'a>,
    val_arg: Node<'a>,
    body: Node<'a>,
    desc: &str,
) -> Option<(Captures<'a>, String)> {
    if body.kind() != "array" {
        return None;
    }
    let items = named_kids(body)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect::<Vec<_>>();
    if items.len() != 2 || !lvar_named(source, items[0], bytes_of(source, key_arg)) {
        return None;
    }
    Some((
        Captures {
            transformed: text(source, val_arg),
            transforming: items[1],
            unchanged: items[0],
        },
        desc.to_string(),
    ))
}

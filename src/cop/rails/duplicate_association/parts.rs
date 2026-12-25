//! Association-declaration parsing subunit for Rails/DuplicateAssociation.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, node_text};
use crate::parse::source::SourceFile;

pub(super) const ASSOCIATIONS: &[&[u8]] = &[
    b"belongs_to",
    b"has_one",
    b"has_many",
    b"has_and_belongs_to_many",
];

pub(super) fn is_active_record_superclass(source: &SourceFile, class_node: Node<'_>) -> bool {
    let Some(superclass) = class_node.child_by_field_name("superclass") else {
        return false;
    };
    let Some(expr) = superclass.named_child(0) else {
        return false;
    };
    match expr.kind() {
        "constant" => node_bytes(source, expr) == b"ApplicationRecord",
        "scope_resolution" => {
            let bytes = node_bytes(source, expr);
            let stripped = bytes.strip_prefix(b"::").unwrap_or(bytes);
            stripped == b"ApplicationRecord" || stripped == b"ActiveRecord::Base"
        }
        _ => false,
    }
}

pub(super) fn body_children<'a>(class_node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = class_node.child_by_field_name("body") else {
        return Vec::new();
    };
    if body.kind() == "body_statement" {
        let mut cur = body.walk();
        return body.named_children(&mut cur).collect();
    }
    vec![body]
}

/// `(name, remaining args)` for association declarations.
pub(super) fn association_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(String, Vec<Node<'a>>)> {
    if node.kind() != "call" || node.child_by_field_name("receiver").is_some() {
        return None;
    }
    let method = call_method_name(source, node)?;
    if !ASSOCIATIONS.contains(&method) {
        return None;
    }
    let args = argument_nodes(node);
    let name_node = args.first().copied()?;
    let name = association_name(source, name_node)?;
    Some((name, args[1..].to_vec()))
}

/// `:name` symbol or string literal association name.
fn association_name(source: &SourceFile, name_node: Node<'_>) -> Option<String> {
    match name_node.kind() {
        "simple_symbol" => {
            let bytes = node_bytes(source, name_node);
            Some(String::from_utf8_lossy(bytes.strip_prefix(b":").unwrap_or(bytes)).into_owned())
        }
        "string" => string_content(source, name_node),
        _ => None,
    }
}

pub(super) fn string_content(source: &SourceFile, string_node: Node<'_>) -> Option<String> {
    let mut cur = string_node.walk();
    let content = string_node
        .named_children(&mut cur)
        .find(|c| c.kind() == "string_content")?;
    Some(node_text(source, content))
}

pub(super) fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair
        .child_by_field_name("key")
        .or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => {
            let bytes = source.as_bytes();
            let text = &bytes[key.start_byte()..key.end_byte()];
            Some(String::from_utf8_lossy(text.strip_prefix(b":").unwrap_or(text)).into_owned())
        }
        "string" => string_key_text(source, key),
        _ => None,
    }
}

/// Quoted string key text via its `string_content` child.
fn string_key_text(source: &SourceFile, key: Node<'_>) -> Option<String> {
    let mut cur = key.walk();
    key.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
}

pub(super) fn pairs_in_arg<'a>(arg: Node<'a>) -> Vec<Node<'a>> {
    match arg.kind() {
        "pair" => vec![arg],
        "hash" => {
            let mut cur = arg.walk();
            arg.named_children(&mut cur)
                .filter(|n| n.kind() == "pair")
                .collect()
        }
        _ => Vec::new(),
    }
}

/// `class_name:` value when the association has a single trailing options hash.
pub(super) fn class_name_option(source: &SourceFile, rest: &[Node<'_>]) -> Option<String> {
    if !options_hash_shape(rest) {
        return None;
    }
    for arg in rest {
        for pair in pairs_in_arg(*arg) {
            if pair_key(source, pair).as_deref() == Some("class_name") {
                let value = pair
                    .child_by_field_name("value")
                    .or_else(|| pair.named_child(1))?;
                return Some(node_text(source, value));
            }
        }
    }
    None
}

/// RuboCop: only when the association takes exactly one argument after the name
/// or trailing kwargs.
fn options_hash_shape(rest: &[Node<'_>]) -> bool {
    if rest.is_empty() {
        return false;
    }
    match rest.len() {
        1 => matches!(rest[0].kind(), "hash" | "pair"),
        _ => rest.iter().all(|a| a.kind() == "pair"),
    }
}

//! Shape matching for `params.require(...).permit(...)` chains.

use tree_sitter::Node;

use super::{is_call_kind, method_is};
use crate::cop::shared::{argument_nodes, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

/// `(send nil? :params)` — a bare `params` reference.
fn bare_params(source: &SourceFile, node: Option<Node<'_>>) -> bool {
    node.is_some_and(|n| n.kind() == "identifier" && node_bytes(source, n) == b"params")
}

/// `params.require(x).permit(args...)`
pub(super) struct RequirePermit<'a> {
    pub(super) require: Node<'a>,
    pub(super) permit_args: Vec<Node<'a>>,
}

/// `params.require(key)` call: bare `params` receiver, single key argument.
fn params_require_call(source: &SourceFile, require: Node<'_>) -> bool {
    is_call_kind(require.kind())
        && method_is(source, require, b"require")
        && bare_params(source, call_receiver(require))
        && argument_nodes(require).len() == 1
}

pub(super) fn match_require_permit<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<RequirePermit<'a>> {
    if !method_is(source, node, b"permit") || argument_nodes(node).is_empty() {
        return None;
    }
    let require = call_receiver(node)?;
    if !params_require_call(source, require) {
        return None;
    }
    Some(RequirePermit {
        require,
        permit_args: argument_nodes(node),
    })
}

/// `params.permit(key: value).require(key)` with one option pair.
pub(super) struct PermitRequire<'a> {
    pub(super) permit: Node<'a>,
    pub(super) hash_arg: Node<'a>,
}

/// Symbol value bytes (`:user` / hash-key `user` / string) for key comparison.
fn key_bytes<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a [u8] {
    let raw = node_bytes(source, node);
    if matches!(node.kind(), "simple_symbol" | "symbol") {
        raw.strip_prefix(b":").unwrap_or(raw)
    } else {
        raw
    }
}

/// Sole argument of a `params.permit(...)` call.
fn single_permit_arg<'a>(source: &'a SourceFile, permit: Node<'a>) -> Option<Node<'a>> {
    if !is_call_kind(permit.kind()) || !method_is(source, permit, b"permit") {
        return None;
    }
    if !bare_params(source, call_receiver(permit)) {
        return None;
    }
    let args = argument_nodes(permit);
    if args.len() != 1 {
        return None;
    }
    Some(args[0])
}

/// The single `key: value` pair of the permit hash argument.
fn single_permit_pair<'a>(_source: &'a SourceFile, hash_arg: Node<'a>) -> Option<Node<'a>> {
    match hash_arg.kind() {
        "hash" => {
            let mut cur = hash_arg.walk();
            let pairs: Vec<Node<'_>> = hash_arg
                .named_children(&mut cur)
                .filter(|c| c.kind() == "pair")
                .collect();
            if pairs.len() != 1 {
                return None;
            }
            Some(pairs[0])
        }
        "pair" => Some(hash_arg),
        _ => None,
    }
}

/// True when the `require` key matches the permit pair key.
fn keys_match(source: &SourceFile, key_arg: Node<'_>, pair_key: Node<'_>) -> bool {
    key_bytes(source, key_arg) == key_bytes(source, pair_key)
}

pub(super) fn match_permit_require<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<PermitRequire<'a>> {
    if !method_is(source, node, b"require") || argument_nodes(node).len() != 1 {
        return None;
    }
    let permit = call_receiver(node)?;
    let hash_arg = single_permit_arg(source, permit)?;
    let key_arg = argument_nodes(node)[0];
    let pair_key = single_permit_pair(source, hash_arg)?.child_by_field_name("key")?;
    if !keys_match(source, key_arg, pair_key) {
        return None;
    }
    Some(PermitRequire { permit, hash_arg })
}

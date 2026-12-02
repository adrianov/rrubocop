//! Trailing RSpec metadata args (after the first description / scope arg).

use tree_sitter::Node;

use crate::cop::rspec::helpers::{bare_rspec_call, call_block, is_metadata_host};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::parse::source::SourceFile;

pub(crate) struct Metadata<'a> {
    pub symbols: Vec<Node<'a>>,
    pub pairs: Vec<Node<'a>>,
    /// Explicit `{ ... }` / bare-hash arg when pairs were taken from it.
    pub hash: Option<Node<'a>>,
}

pub(crate) fn from_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Metadata<'a>> {
    if call_block(node).is_none() {
        return None;
    }
    if !bare_rspec_call(source, node).is_some_and(is_metadata_host) {
        return None;
    }
    let mut args = argument_nodes(node);
    if args.is_empty() {
        return Some(Metadata {
            symbols: Vec::new(),
            pairs: Vec::new(),
            hash: None,
        });
    }
    // RuboCop Metadata matcher skips the first arg (description / hook scope).
    args.remove(0);
    Some(split_metadata(args))
}

fn split_metadata(args: Vec<Node<'_>>) -> Metadata<'_> {
    if let Some(last) = args.last().copied() {
        if matches!(last.kind(), "hash" | "bare_hash") {
            return Metadata {
                symbols: args[..args.len() - 1].to_vec(),
                pairs: hash_pairs(last),
                hash: Some(last),
            };
        }
    }
    let pair_start = args
        .iter()
        .rposition(|a| a.kind() != "pair")
        .map(|i| i + 1)
        .unwrap_or(0);
    Metadata {
        symbols: args[..pair_start].to_vec(),
        pairs: args[pair_start..].to_vec(),
        hash: None,
    }
}

fn hash_pairs(hash: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = hash.walk();
    hash.named_children(&mut cur)
        .filter(|n| n.kind() == "pair")
        .collect()
}

pub(crate) fn is_sym(node: Node<'_>) -> bool {
    matches!(node.kind(), "simple_symbol" | "symbol")
}

pub(crate) fn pair_key_bytes<'a>(source: &'a SourceFile, pair: Node<'_>) -> Option<&'a [u8]> {
    let key = pair.child_by_field_name("key")?;
    let b = node_bytes(source, key);
    Some(match key.kind() {
        "hash_key_symbol" => b,
        "simple_symbol" | "symbol" => b.strip_prefix(b":").unwrap_or(b),
        _ => b,
    })
}

pub(crate) fn pair_is_true(pair: Node<'_>) -> bool {
    pair.child_by_field_name("value")
        .is_some_and(|v| v.kind() == "true")
}

pub(crate) fn trailing_symbols<'a>(symbols: &[Node<'a>]) -> Vec<Node<'a>> {
    symbols
        .iter()
        .rev()
        .take_while(|n| is_sym(**n))
        .copied()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

pub(crate) fn sym_sort_key<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    let b = node_bytes(source, node);
    b.strip_prefix(b":").unwrap_or(b)
}

pub(crate) fn braced_hash(source: &SourceFile, hash: Node<'_>) -> bool {
    source.as_bytes().get(hash.start_byte()) == Some(&b'{')
}

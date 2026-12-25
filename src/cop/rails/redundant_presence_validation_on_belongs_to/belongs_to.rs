//! `belongs_to` association lookup for validated foreign keys.

use tree_sitter::Node;

use super::{pair_key_sym, pair_value, symbol_value};
use crate::cop::shared::{argument_nodes, call_method_name};
use crate::parse::source::SourceFile;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

pub(super) fn first_symbol_arg<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    let args = argument_nodes(node);
    let first = args.first()?;
    match first.kind() {
        "simple_symbol" | "symbol" => symbol_value(source, *first),
        _ => None,
    }
}

pub(super) fn belongs_to_calls<'a>(source: &'a SourceFile, body: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = body.walk();
    body.named_children(&mut cur)
        .filter(|c| is_call_kind(c.kind()) && call_method_name(source, *c) == Some(b"belongs_to"))
        .collect()
}

/// Value of a `foreign_key: :x` option when it is the first pair of the options hash.
fn foreign_key_first_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    for arg in argument_nodes(node).into_iter().skip(1) {
        for pair in option_pair_args(arg) {
            if pair_key_sym(source, pair) == Some("foreign_key") {
                let value = pair_value(source, pair)?;
                return match value.kind() {
                    "simple_symbol" | "symbol" => symbol_value(source, value),
                    _ => None,
                };
            }
        }
    }
    None
}

/// `optional: true` / `required: false` as the first pair of the options hash.
pub(super) fn is_optional(source: &SourceFile, node: Node<'_>) -> bool {
    for arg in argument_nodes(node).into_iter().skip(1) {
        for pair in option_pair_args(arg) {
            let key = pair_key_sym(source, pair);
            let value = pair_value(source, pair).map(|v| v.kind());
            if (key == Some("optional") && value == Some("true"))
                || (key == Some("required") && value == Some("false"))
            {
                return true;
            }
        }
    }
    false
}

/// Option pairs of one argument: a bare kwarg pair or every pair of an
/// explicit hash.
fn option_pair_args(node: Node<'_>) -> Vec<Node<'_>> {
    match node.kind() {
        "pair" => vec![node],
        "hash" => super::hash_pairs(node),
        _ => Vec::new(),
    }
}

/// Resolution outcome for one `belongs_to` call against the key.
enum IdKeyMatch<'a> {
    Take(Node<'a>),
    Skip,
}

/// One call's outcome for a `_id`-suffixed key.
fn id_key_call_outcome<'a>(
    source: &'a SourceFile,
    call: Node<'a>,
    key: &str,
    stripped: &str,
) -> Option<IdKeyMatch<'a>> {
    let name = first_symbol_arg(source, call)?;
    if name == stripped {
        return match foreign_key_first_value(source, call) {
            Some(fk) if fk == key => Some(IdKeyMatch::Take(call)),
            Some(_) => Some(IdKeyMatch::Skip),
            None => Some(IdKeyMatch::Take(call)),
        };
    }
    (name == key && foreign_key_first_value(source, call) == Some(key))
        .then(|| IdKeyMatch::Take(call))
}

/// Match a `belongs_to :user` call for a `user_id` key, honoring `foreign_key:`.
fn belongs_to_for_id_key<'a>(
    source: &'a SourceFile,
    calls: &[Node<'a>],
    key: &str,
    stripped: &str,
) -> Option<Node<'a>> {
    for call in calls {
        match id_key_call_outcome(source, *call, key, stripped) {
            Some(IdKeyMatch::Take(node)) => return Some(node),
            _ => continue,
        }
    }
    None
}

/// The `belongs_to` association a validated key refers to, if required.
pub(super) fn belongs_to_for<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    key: &str,
) -> Option<Node<'a>> {
    let calls = belongs_to_calls(source, body);
    if let Some(stripped) = key.strip_suffix("_id") {
        belongs_to_for_id_key(source, &calls, key, stripped)
    } else {
        calls
            .into_iter()
            .find(|c| first_symbol_arg(source, *c) == Some(key))
    }
}

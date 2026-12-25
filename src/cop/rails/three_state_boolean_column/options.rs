//! Options-hash and `change_column_null` analysis.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::parse::source::SourceFile;

pub(super) fn is_def_kind(kind: &str) -> bool {
    matches!(kind, "method" | "singleton_method")
}

pub(super) fn symbol_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let kind = node.kind();
    if kind != "hash_key_symbol" && kind != "simple_symbol" && kind != "symbol" {
        return None;
    }
    let bytes = node_bytes(source, node);
    Some(bytes.strip_prefix(b":").unwrap_or(bytes))
}

pub(super) fn string_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .map(|c| node_bytes(source, c))
}

/// `(sym :boolean)` or `(str "boolean")`.
pub(super) fn is_boolean_type(source: &SourceFile, node: Node<'_>) -> bool {
    symbol_name(source, node) == Some(b"boolean") || string_value(source, node) == Some(b"boolean")
}

pub(super) fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn pair_key<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<&'a [u8]> {
    symbol_name(source, pair.child_by_field_name("key")?)
}

/// `(pair (sym <key>) <predicate>)` inside the options.
fn has_pair(source: &SourceFile, pairs: &[Node<'_>], key: &[u8], value_kind: &str) -> bool {
    pairs.iter().any(|p| {
        let key_ok = pair_key(source, *p) == Some(key);
        let value_ok = p.child_by_field_name("value").is_some_and(|v| {
            if value_kind == "!nil" {
                v.kind() != "nil"
            } else {
                v.kind() == value_kind
            }
        });
        key_ok && value_ok
    })
}

fn option_pairs<'a>(_source: &SourceFile, options: Option<Node<'a>>) -> Option<Vec<Node<'a>>> {
    let options = options?;
    match options.kind() {
        "hash" => {
            let mut cur = options.walk();
            Some(
                options
                    .named_children(&mut cur)
                    .filter(|c| c.kind() == "pair")
                    .collect(),
            )
        }
        // Trailing kwargs attach to the call — collect every sibling pair.
        "pair" => sibling_pairs(options),
        _ => None,
    }
}

fn sibling_pairs<'a>(options: Node<'a>) -> Option<Vec<Node<'a>>> {
    let parent = options.parent()?;
    let mut cur = parent.walk();
    Some(
        parent
            .named_children(&mut cur)
            .filter(|c| c.kind() == "pair")
            .collect(),
    )
}

/// `(hash <(pair (sym :default) !nil?) (pair (sym :null) false) ...>)`.
/// Trailing kwargs count as the options hash.
pub(super) fn required(source: &SourceFile, options: Option<Node<'_>>) -> bool {
    let Some(pairs) = option_pairs(source, options) else {
        return false;
    };
    has_pair(source, &pairs, b"default", "!nil") && has_pair(source, &pairs, b"null", "false")
}

/// Reference matches only the table — the column argument is a wildcard.
fn matches_change_column_null(source: &SourceFile, node: Node<'_>, table: Node<'_>) -> bool {
    let args = argument_nodes(node);
    args.len() >= 3
        && node_bytes(source, args[0]) == node_bytes(source, table)
        && args[2].kind() == "false"
}

fn is_change_column_null_call(source: &SourceFile, node: Node<'_>, table: Node<'_>) -> bool {
    is_call_kind(node.kind())
        && call_receiver(node).is_none()
        && call_method_name(source, node) == Some(b"change_column_null")
        && matches_change_column_null(source, node, table)
}

fn for_each_node(node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        for_each_node(child, f);
    }
}

/// `change_column_null <table> <column> false` within the same method def
/// (def_node_search compares argument nodes by source equality).
pub(super) fn has_change_column_null(
    source: &SourceFile,
    def_node: Node<'_>,
    table: Node<'_>,
    _column: Node<'_>,
) -> bool {
    let mut found = false;
    for_each_node(def_node, &mut |node| {
        found |= is_change_column_null_call(source, node, table);
    });
    found
}

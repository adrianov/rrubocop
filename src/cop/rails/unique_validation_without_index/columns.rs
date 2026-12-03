//! Uniqueness option + column set extraction.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_text};
use crate::parse::source::SourceFile;

fn pluralize(name: &str) -> String {
    let mut s = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                s.push('_');
            }
            s.extend(c.to_lowercase());
        } else {
            s.push(c);
        }
    }
    if s.ends_with('s') {
        s
    } else if s.ends_with('y') && s.len() > 1 {
        format!("{}ies", &s[..s.len() - 1])
    } else {
        format!("{s}s")
    }
}

pub(super) fn table_name_from_class(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "class" {
            let text = node_text(source, n.child_by_field_name("name")?);
            return Some(pluralize(text.rsplit("::").next().unwrap_or(&text)));
        }
        p = n.parent();
    }
    None
}

fn pair_key_is(source: &SourceFile, pair: Node<'_>, name: &str) -> bool {
    pair.child_by_field_name("key")
        .or_else(|| pair.named_child(0))
        .is_some_and(|k| node_text(source, k).trim_start_matches(':') == name)
}

fn pair_value<'a>(pair: Node<'a>) -> Option<Node<'a>> {
    pair.child_by_field_name("value")
        .or_else(|| pair.named_child(1))
}

fn uniqueness_in_hash<'a>(source: &'a SourceFile, arg: Node<'a>) -> Option<Node<'a>> {
    for pair in named_kids(arg) {
        if pair.kind() == "pair" && pair_key_is(source, pair, "uniqueness") {
            return pair_value(pair);
        }
    }
    None
}

pub(super) fn uniqueness_part<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    for arg in argument_nodes(node) {
        if arg.kind() == "pair" && pair_key_is(source, arg, "uniqueness") {
            return pair_value(arg);
        }
        if arg.kind() == "hash" {
            if let Some(v) = uniqueness_in_hash(source, arg) {
                return Some(v);
            }
        }
    }
    None
}

fn symbol_or_string(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(node_text(source, node).trim_start_matches(':').to_string()),
        "string" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| n.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

fn insert_scope_cols(source: &SourceFile, val: Node<'_>, cols: &mut HashSet<String>) {
    match val.kind() {
        "simple_symbol" | "string" => {
            if let Some(c) = symbol_or_string(source, val) {
                cols.insert(c);
            }
        }
        "array" => {
            for n in named_kids(val) {
                if let Some(c) = symbol_or_string(source, n) {
                    cols.insert(c);
                }
            }
        }
        _ => {}
    }
}

fn add_scope_cols(source: &SourceFile, uniq: Node<'_>, cols: &mut HashSet<String>) {
    if uniq.kind() != "hash" {
        return;
    }
    for pair in named_kids(uniq) {
        if pair.kind() != "pair" || !pair_key_is(source, pair, "scope") {
            continue;
        }
        if let Some(val) = pair_value(pair) {
            insert_scope_cols(source, val, cols);
        }
    }
}

pub(super) fn column_names(
    source: &SourceFile,
    node: Node<'_>,
    uniq: Node<'_>,
) -> Option<HashSet<String>> {
    let first = argument_nodes(node).into_iter().next()?;
    let mut cols = HashSet::new();
    cols.insert(symbol_or_string(source, first)?);
    add_scope_cols(source, uniq, &mut cols);
    Some(cols)
}

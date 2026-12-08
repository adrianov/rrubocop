//! Map `belongs_to` association names to foreign-key columns.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, for_each_descendant, node_text};
use crate::parse::source::SourceFile;

fn symbol_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" | "bare_symbol" => {
            Some(node_text(source, node).trim_start_matches(':').to_string())
        }
        "identifier" => Some(node_text(source, node)),
        _ => None,
    }
}

fn belongs_to_names(source: &SourceFile, class: Node<'_>) -> HashSet<String> {
    let mut names = HashSet::new();
    let Some(body) = class.child_by_field_name("body") else {
        return names;
    };
    for_each_descendant(body, |n| {
        if !matches!(n.kind(), "call" | "command") {
            return;
        }
        if call_method_name(source, n) != Some(b"belongs_to") {
            return;
        }
        if let Some(name) = argument_nodes(n).into_iter().next().and_then(|a| symbol_name(source, a))
        {
            names.insert(name);
        }
    });
    names
}

fn enclosing_class(node: Node<'_>) -> Option<Node<'_>> {
    let mut p = node.parent();
    while let Some(n) = p {
        if n.kind() == "class" {
            return Some(n);
        }
        p = n.parent();
    }
    None
}

fn resolve_col(name: String, belongs: &HashSet<String>) -> String {
    if belongs.contains(&name) {
        format!("{name}_id")
    } else {
        name
    }
}

pub(super) fn resolve_columns(
    source: &SourceFile,
    node: Node<'_>,
    cols: HashSet<String>,
) -> HashSet<String> {
    let belongs = enclosing_class(node)
        .map(|c| belongs_to_names(source, c))
        .unwrap_or_default();
    cols.into_iter()
        .map(|c| resolve_col(c, &belongs))
        .collect()
}

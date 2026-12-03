//! Irreversible migration statement rules.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, named_kids, node_text};
use crate::parse::source::SourceFile;

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    Some(node_text(source, key).trim_start_matches(':').to_string())
}

fn has_key(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    for arg in argument_nodes(node) {
        let pairs = if arg.kind() == "hash" {
            named_kids(arg)
        } else if arg.kind() == "pair" {
            vec![arg]
        } else {
            continue;
        };
        if pairs
            .iter()
            .any(|p| p.kind() == "pair" && pair_key(source, *p).as_deref() == Some(name))
        {
            return true;
        }
    }
    false
}

fn drop_table_has_block(node: Node<'_>) -> bool {
    node.child_by_field_name("block").is_some()
        || node.parent().is_some_and(|p| {
            matches!(p.kind(), "block" | "do_block")
                && p.child_by_field_name("method")
                    .or_else(|| p.named_child(0))
                    .is_some_and(|s| s.id() == node.id())
        })
        || argument_nodes(node)
            .iter()
            .any(|a| a.kind() == "block_pass")
}

fn drop_table_action(node: Node<'_>) -> Option<&'static str> {
    (!drop_table_has_block(node)).then_some("drop_table(without block)")
}

fn remove_column_action(node: Node<'_>) -> Option<&'static str> {
    (argument_nodes(node).len() < 3).then_some("remove_column(without type)")
}

fn remove_index_action(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    (!has_key(source, node, "column") && argument_nodes(node).len() < 2)
        .then_some("remove_index(without column)")
}

fn remove_fk_action(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    (argument_nodes(node).len() < 2
        && !has_key(source, node, "to_table")
        && !has_key(source, node, "column"))
    .then_some("remove_foreign_key(without table)")
}

pub(super) fn irreversible_action(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
) -> Option<&'static str> {
    match method {
        b"change_column" => Some("change_column"),
        b"execute" => Some("execute"),
        b"drop_table" => drop_table_action(node),
        b"remove_column" => remove_column_action(node),
        b"remove_index" => remove_index_action(source, node),
        b"remove_foreign_key" => remove_fk_action(source, node),
        _ => None,
    }
}

//! Rails/CreateTableWithTimestamps — require timestamps on `create_table`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, for_each_descendant, node_bytes,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CreateTableWithTimestamps;

const MSG: &str = "Add timestamps when creating a new table.";

fn pair_id_false(source: &SourceFile, n: Node<'_>) -> bool {
    let key = n.child_by_field_name("key").or_else(|| n.named_child(0));
    let val = n.child_by_field_name("value").or_else(|| n.named_child(1));
    let (Some(key), Some(val)) = (key, val) else {
        return false;
    };
    let key_bytes = node_bytes(source, key);
    matches!(key.kind(), "hash_key_symbol" | "simple_symbol")
        && key_bytes.strip_prefix(b":").unwrap_or(key_bytes) == b"id"
        && val.kind() == "false"
}

fn has_id_false(source: &SourceFile, node: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(node, |n| {
        if n.kind() == "pair" && pair_id_false(source, n) {
            found = true;
        }
    });
    found
}

fn datetime_has_timestamp(source: &SourceFile, n: Node<'_>) -> bool {
    if call_method_name(source, n) != Some(b"datetime") {
        return false;
    }
    argument_nodes(n).iter().any(|arg| {
        let text = String::from_utf8_lossy(node_bytes(source, *arg));
        text.contains("created_at") || text.contains("updated_at")
    })
}

fn timestamps_included(source: &SourceFile, body: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(body, |n| {
        if matches!(n.kind(), "call" | "command")
            && (call_method_name(source, n) == Some(b"timestamps")
                || datetime_has_timestamp(source, n))
        {
            found = true;
        }
    });
    found
}

fn do_block_child<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .find(|n| matches!(n.kind(), "block" | "do_block"))
}

fn block_pass_timestamps(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node).iter().any(|arg| {
        if !matches!(arg.kind(), "block_argument" | "block_pass") {
            return false;
        }
        arg.named_child(0).is_some_and(|inner| {
            matches!(inner.kind(), "simple_symbol")
                && node_bytes(source, inner).ends_with(b"timestamps")
        })
    })
}

fn has_timestamps(source: &SourceFile, node: Node<'_>) -> bool {
    block_pass_timestamps(source, node)
        || do_block_child(node).is_some_and(|b| timestamps_included(source, b))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"create_table") || call_receiver(node).is_some() {
        return None;
    }
    if has_id_false(source, node) || has_timestamps(source, node) {
        return None;
    }
    Some(Hit::node(node, MSG.to_string()))
}

impl Cop for CreateTableWithTimestamps {
    fn name(&self) -> &'static str {
        "Rails/CreateTableWithTimestamps"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/db/migrate/*.rb", "**/db/schema.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"create_table"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        CreateTableWithTimestamps,
        "cops/rails/create_table_with_timestamps"
    );
}

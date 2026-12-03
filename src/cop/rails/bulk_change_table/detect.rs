//! Rails/BulkChangeTable — suggest `bulk: true` for combinable alter queries.

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BulkChangeTable;

const MSG_CHANGE_TABLE: &str = "You can combine alter queries using `bulk: true` options.";

fn combinable(method: &[u8]) -> bool {
    matches!(
        method,
        b"primary_key"
            | b"column"
            | b"string"
            | b"text"
            | b"integer"
            | b"bigint"
            | b"float"
            | b"decimal"
            | b"numeric"
            | b"datetime"
            | b"timestamp"
            | b"time"
            | b"date"
            | b"binary"
            | b"boolean"
            | b"json"
            | b"virtual"
            | b"remove"
            | b"change"
            | b"timestamps"
            | b"remove_timestamps"
            | b"index"
            | b"remove_index"
            | b"rename_index"
            | b"belongs_to"
            | b"references"
            | b"remove_references"
            | b"remove_belongs_to"
            | b"foreign_key"
            | b"remove_foreign_key"
            | b"check_constraint"
            | b"remove_check_constraint"
    )
}

fn pair_is_bulk_true(source: &SourceFile, pair: Node<'_>) -> bool {
    if pair.kind() != "pair" {
        return false;
    }
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0));
    let val = pair.child_by_field_name("value").or_else(|| pair.named_child(1));
    match (key, val) {
        (Some(key), Some(val)) => {
            node_text(source, key).trim_start_matches(':') == "bulk" && val.kind() == "true"
        }
        _ => false,
    }
}

fn arg_pairs(arg: Node<'_>) -> Vec<Node<'_>> {
    if arg.kind() == "hash" {
        named_kids(arg)
    } else if arg.kind() == "pair" {
        vec![arg]
    } else {
        Vec::new()
    }
}

fn has_bulk_true(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node)
        .into_iter()
        .flat_map(arg_pairs)
        .any(|pair| pair_is_bulk_true(source, pair))
}

fn count_combinable(source: &SourceFile, body: Node<'_>, param: &[u8]) -> usize {
    let mut n = 0;
    crate::cop::shared::for_each_descendant(body, |child| {
        if !matches!(child.kind(), "call" | "command") {
            return;
        }
        let Some(recv) = call_receiver(child) else {
            return;
        };
        if recv.kind() != "identifier" || node_bytes(source, recv) != param {
            return;
        }
        if call_method_name(source, child).is_some_and(combinable) {
            n += 1;
        }
    });
    n
}

fn block_param<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("parameters").and_then(|p| {
        let mut cur = p.walk();
        p.named_children(&mut cur)
            .find(|n| n.kind() == "identifier")
            .map(|n| node_bytes(source, n))
    })
}

fn block_body(node: Node<'_>) -> Node<'_> {
    node.child_by_field_name("body")
        .or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .find(|n| matches!(n.kind(), "body_statement" | "block_body"))
        })
        .unwrap_or(node)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let send = node.parent().filter(|p| matches!(p.kind(), "call" | "command"))?;
    if call_method_name(source, send) != Some(b"change_table") || has_bulk_true(source, send) {
        return None;
    }
    let param = block_param(source, node)?;
    if count_combinable(source, block_body(node), param) < 2 {
        return None;
    }
    Some(Hit::node(send, MSG_CHANGE_TABLE.to_string()))
}

impl Cop for BulkChangeTable {
    fn name(&self) -> &'static str {
        "Rails/BulkChangeTable"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/db/migrate/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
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
    crate::cop_fixture_tests!(BulkChangeTable, "cops/rails/bulk_change_table");
}

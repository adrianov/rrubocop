//! Rails/NotNullColumn — don't add NOT NULL columns without defaults.

use tree_sitter::Node;

use super::super::util::{Hit, emit};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NotNullColumn;

const MSG: &str = "Do not add a NOT NULL column without a default value.";

fn pairs_of<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    for arg in argument_nodes(node) {
        if arg.kind() == "hash" {
            out.extend(named_kids(arg).into_iter().filter(|p| p.kind() == "pair"));
        } else if arg.kind() == "pair" {
            out.push(arg);
        }
    }
    out
}

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    match key.kind() {
        "hash_key_symbol" | "simple_symbol" => {
            Some(node_text(source, key).trim_start_matches(':').to_string())
        }
        _ => None,
    }
}

fn null_false(source: &SourceFile, pairs: &[Node<'_>]) -> bool {
    pairs.iter().any(|p| {
        pair_key(source, *p).as_deref() == Some("null")
            && p.child_by_field_name("value")
                .or_else(|| p.named_child(1))
                .is_some_and(|v| v.kind() == "false")
    })
}

fn has_default(source: &SourceFile, pairs: &[Node<'_>]) -> bool {
    pairs.iter().any(|p| {
        pair_key(source, *p).as_deref() == Some("default")
            && p.child_by_field_name("value")
                .or_else(|| p.named_child(1))
                .is_some_and(|v| v.kind() != "nil")
    })
}

fn type_is_virtual_or_text(source: &SourceFile, type_node: Node<'_>) -> bool {
    matches!(
        node_text(source, type_node).trim_start_matches(':'),
        "virtual" | "text"
    )
}

fn bad_null(source: &SourceFile, node: Node<'_>) -> bool {
    let pairs = pairs_of(node);
    null_false(source, &pairs) && !has_default(source, &pairs)
}

fn add_column_hit(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let args = argument_nodes(node);
    if args.len() >= 3 && type_is_virtual_or_text(source, args[2]) {
        return None;
    }
    Some(Hit::node(node, MSG.to_string()))
}

fn top_level_hit(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    if call_receiver(node).is_some() || !bad_null(source, node) {
        return None;
    }
    match method {
        b"add_column" => add_column_hit(source, node),
        b"add_reference" => Some(Hit::node(node, MSG.to_string())),
        _ => None,
    }
}

fn change_table_param<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    let send = node
        .child_by_field_name("method")
        .or_else(|| node.named_child(0))?;
    if call_method_name(source, send) != Some(b"change_table") {
        return None;
    }
    node.child_by_field_name("parameters").and_then(|p| {
        let mut cur = p.walk();
        p.named_children(&mut cur)
            .find(|n| n.kind() == "identifier")
            .map(|n| node_bytes(source, n))
    })
}

fn emit_change_table(
    cop: &NotNullColumn,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(param) = change_table_param(source, node) else {
        return;
    };
    crate::cop::shared::for_each_descendant(node, |n| {
        if !matches!(n.kind(), "call" | "command") {
            return;
        }
        let Some(recv) = call_receiver(n) else {
            return;
        };
        if recv.kind() != "identifier" || node_bytes(source, recv) != param {
            return;
        }
        if bad_null(source, n) {
            emit(cop, source, Hit::node(n, MSG.to_string()), diagnostics, corrections);
        }
    });
}

impl Cop for NotNullColumn {
    fn name(&self) -> &'static str {
        "Rails/NotNullColumn"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/db/migrate/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if matches!(node.kind(), "call" | "command") {
            if let Some(hit) = top_level_hit(source, node) {
                emit(self, source, hit, diagnostics, &mut corrections);
            }
            return;
        }
        if matches!(node.kind(), "block" | "do_block") {
            emit_change_table(self, source, node, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NotNullColumn, "cops/rails/not_null_column");
}

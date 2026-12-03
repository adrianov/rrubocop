//! Performance/RedundantMerge — `hash[key] = value` instead of `hash.merge!(key: value)`.

mod memo;
mod rewrite;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, named_kids};
use crate::cop::shared::node_text;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use memo::each_with_object_used;
use rewrite::rewrite;

use super::node_facts::{pure, value_used};
use super::util::{Hit, emit_opt};

pub struct RedundantMerge;

/// Pair nodes of `merge!(a: 1)` / `merge!({a: 1})`; `None` for other shapes.
fn merge_pairs<'a>(source: &SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    if call_method_name(source, node)? != b"merge!" {
        return None;
    }
    let args = argument_nodes(node);
    match args.as_slice() {
        [hash] if hash.kind() == "hash" => Some(named_kids(*hash)),
        [_, ..] if args.iter().all(|a| matches!(a.kind(), "pair" | "hash_splat_argument")) => Some(args),
        _ => None,
    }
}

fn redundant(source: &SourceFile, node: Node<'_>, recv: Node<'_>, pairs: &[Node<'_>], max: usize) -> bool {
    let simple = pairs.iter().all(|p| p.kind() == "pair");
    let few = pairs.len() <= max && (pairs.len() < 2 || pure(source, recv));
    let used = value_used(node) && !each_with_object_used(source, node, recv);
    !pairs.is_empty() && simple && few && !used
}

fn has_rocket(pair: Node<'_>) -> bool {
    (0..pair.child_count()).any(|i| pair.child(i as u32).is_some_and(|c| c.kind() == "=>"))
}

fn assignment(source: &SourceFile, recv: Node<'_>, pair: Node<'_>) -> Option<String> {
    let (key, value) = (pair.child_by_field_name("key")?, pair.child_by_field_name("value")?);
    let key = if has_rocket(pair) { node_text(source, key) } else { format!(":{}", node_text(source, key)) };
    Some(format!("{}[{key}] = {}", node_text(source, recv), node_text(source, value)))
}

/// One `recv[key] = value` line per pair, when the `merge!` is redundant.
fn assignments(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Vec<String>> {
    let (recv, pairs) = (call_receiver(node)?, merge_pairs(source, node)?);
    redundant(source, node, recv, &pairs, config.get_usize("MaxKeyValuePairs", 2)).then_some(())?;
    pairs.iter().map(|p| assignment(source, recv, *p)).collect()
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let lines = assignments(source, node, config)?;
    let msg = format!("Use `{}` instead of `{}`.", lines.join("; "), node_text(source, node));
    let (target, text) = rewrite(source, node, &lines, config.get_usize("IndentationWidth", 2));
    Some(Hit::node(node, msg).edit(target.start_byte(), target.end_byte(), text))
}

impl Cop for RedundantMerge {
    fn name(&self) -> &'static str {
        "Performance/RedundantMerge"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"merge!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node, config), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantMerge, "cops/performance/redundant_merge");
}

//! Performance/FlatMap — `flat_map` instead of `map...flatten(1)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, block_of, emit_opt, is_call};

pub struct FlatMap;

const BEWARE: &str = " Beware, `flat_map` only flattens 1 level and `flatten` can be used to flatten multiple levels.";

/// `map` / `collect` call carrying a block or a lone `&block` argument.
fn map_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let named = is_call(node) && matches!(call_method_name(source, node)?, b"map" | b"collect");
    let args = argument_nodes(node);
    let block_pass = block_of(node).is_none() && matches!(args.as_slice(), [a] if a.kind() == "block_argument");
    let literal_block = block_of(node).is_some() && args.is_empty();
    (named && (block_pass || literal_block)).then_some(node)
}

/// `Some(None)` = `flatten` without arguments, `Some(Some(1))` = `flatten(1)`.
fn flatten_level(source: &SourceFile, node: Node<'_>) -> Option<Option<i64>> {
    match argument_nodes(node).as_slice() {
        [] => Some(None),
        [arg] if arg.kind() == "integer" => Some(node_text(source, *arg).parse().ok()),
        _ => None,
    }
}

/// Message suffix, or `None` when `flatten` should not be reported.
fn note(level: Option<i64>, warn: bool) -> Option<&'static str> {
    match level {
        None if warn => Some(BEWARE),
        Some(1) => Some(""),
        _ => None,
    }
}

fn message(source: &SourceFile, sel: Node<'_>, flatten: Node<'_>, note: &str) -> String {
    let (map, flat) = (node_text(source, sel), node_text(source, flatten));
    format!("Use `flat_map` instead of `{map}...{flat}`.{note}")
}

fn report(source: &SourceFile, node: Node<'_>, map: Node<'_>, note: &str) -> Option<Hit> {
    let (sel, flatten) = (method_node(map)?, method_node(node)?);
    Some(Hit::new(sel.start_byte(), node.end_byte(), message(source, sel, flatten, note)))
}

/// `flatten(1)` is rewritten to `flat_map`; bare `flatten` is only reported.
fn rewrite(hit: Hit, map: Node<'_>, node: Node<'_>) -> Option<Hit> {
    let sel = method_node(map)?;
    Some(
        hit.edit(map.end_byte(), node.end_byte(), "")
            .edit(sel.start_byte(), sel.end_byte(), "flat_map"),
    )
}

fn offense(source: &SourceFile, node: Node<'_>, warn: bool) -> Option<Hit> {
    let map = call_receiver(node).and_then(|r| map_call(source, r))?;
    let level = flatten_level(source, node)?;
    let hit = report(source, node, map, note(level, warn)?)?;
    if level.is_some() { rewrite(hit, map, node) } else { Some(hit) }
}

impl Cop for FlatMap {
    fn name(&self) -> &'static str {
        "Performance/FlatMap"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"flatten", b"flatten!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config.get_bool("EnabledForFlattenWithoutParams", false)),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FlatMap, "cops/performance/flat_map");
}

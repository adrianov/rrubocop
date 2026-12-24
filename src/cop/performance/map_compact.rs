//! Performance/MapCompact — `filter_map` instead of `map { ... }.compact`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{block_of, emit_opt, Hit};

pub struct MapCompact;

fn map_call<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !matches!(call_method_name(source, node), Some(b"map" | b"collect")) {
        return None;
    }
    let args = argument_nodes(node);
    let sym_pass = block_of(node).is_none()
        && matches!(args.as_slice(), [a] if a.kind() == "block_argument"
            && named_kids(*a).first().is_some_and(|s| s.kind() == "simple_symbol"));
    let literal = block_of(node).is_some_and(|b| b.child_by_field_name("parameters").is_some());
    (sym_pass || literal).then_some(node)
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if config.get_f64("TargetRubyVersion", 2.7) < 2.7 {
        return None;
    }
    if call_method_name(source, node) != Some(b"compact") || !argument_nodes(node).is_empty() {
        return None;
    }
    let map = call_receiver(node).and_then(|r| map_call(source, r))?;
    Some(compact_hit(map, node)?)
}

fn compact_hit(map: Node<'_>, compact: Node<'_>) -> Option<Hit> {
    let map_sel = method_node(map)?;
    let compact_sel = method_node(compact)?;
    Some(compact_edits(map_sel, compact_sel, compact))
}

fn compact_edits(map_sel: Node<'_>, compact_sel: Node<'_>, compact: Node<'_>) -> Hit {
    let dot = compact
        .child_by_field_name("operator")
        .unwrap_or(compact_sel);
    Hit::new(
        map_sel.start_byte(),
        compact_sel.end_byte(),
        "Use `filter_map` instead.".into(),
    )
    .edit(map_sel.start_byte(), map_sel.end_byte(), "filter_map")
    .edit(dot.start_byte(), compact.end_byte(), "")
}

impl Cop for MapCompact {
    fn name(&self) -> &'static str {
        "Performance/MapCompact"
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
        &[b"compact"]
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
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MapCompact, "cops/performance/map_compact");
}

//! Style/MapToSet — pass a block to `to_set` instead of `map.to_set`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids, node_bytes,
    push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MapToSet;

fn block_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| matches!(c.kind(), "block" | "do_block"))
}

const MSG: &str = "Pass a block to `to_set` instead of calling `{method}.to_set`.";

struct Hit<'a> {
    map_selector: Node<'a>,
    to_set: Node<'a>,
    method: &'a [u8],
}

/// `x.map { … }.to_set` or `x.map(&:sym).to_set` (csend forms included).
fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit<'a>> {
    if call_method_name(source, node)? != b"to_set" {
        return None;
    }
    // Reference patterns match a bare `to_set`; `.to_set(&:blk)` already
    // carries its own transformation, so `map` cannot be folded into it.
    if !argument_nodes(node).is_empty() {
        return None;
    }
    let map_call = call_receiver(node)?;
    let method = call_method_name(source, map_call)?;
    if !matches!(method, b"map" | b"collect") {
        return None;
    }
    if !maps_via_block(map_call) {
        return None;
    }
    Some(Hit {
        map_selector: method_node(map_call)?,
        to_set: node,
        method,
    })
}

/// Does the map call iterate via a block (literal or `&:sym` pass)?
fn maps_via_block(map_call: Node<'_>) -> bool {
    if block_of(map_call).is_some() {
        return true;
    }
    // `(block_pass sym)` — only a literal `&:sym` folds; `&blk` does not.
    matches!(argument_nodes(map_call).as_slice(), [a]
        if a.kind() == "block_argument" && named_kids(*a).first().is_some_and(|k| k.kind() == "simple_symbol"))
}

/// Remove `.to_set`; rewrite the map selector to `to_set`.
fn correction_edits(hit: &Hit<'_>) -> Option<Vec<(usize, usize, String)>> {
    // `to_set` already carrying its own block is left alone (offense only).
    if block_of(hit.to_set).is_some() {
        return Some(Vec::new());
    }
    let mut edits = Vec::new();
    let to_set_sel = method_node(hit.to_set)?;
    edits.extend(dot_removal(hit, to_set_sel.end_byte()));
    edits.push((
        hit.map_selector.start_byte(),
        hit.map_selector.end_byte(),
        "to_set".into(),
    ));
    Some(edits)
}

/// Edit dropping the `.to_set` selector, if it has a plain dot operator.
fn dot_removal<'a>(hit: &Hit<'a>, sel_end: usize) -> Option<(usize, usize, String)> {
    let dot = hit
        .to_set
        .children(&mut hit.to_set.walk())
        .find(|c| !c.is_named() && matches!(c.kind(), "." | "&."))?;
    Some((dot.start_byte(), sel_end, String::new()))
}

impl Cop for MapToSet {
    fn name(&self) -> &'static str {
        "Style/MapToSet"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_set"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = detect(source, node) else {
            return;
        };
        let mut diag = build_diagnostic(self, source, &hit);
        let edits = correction_edits(&hit).unwrap_or_default();
        diag.correctable = !edits.is_empty();
        for (s, e, t) in edits {
            push_replace(&mut corrections, s, e, t, self.name());
        }
        diag.corrected = diag.correctable;
        diagnostics.push(diag);
    }
}

fn build_diagnostic(cop: &MapToSet, source: &SourceFile, hit: &Hit<'_>) -> Diagnostic {
    let (line, col) = source.offset_to_line_col(hit.map_selector.start_byte());
    let msg = MSG.replace("{method}", &String::from_utf8_lossy(&hit.method));
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node_bytes(source, hit.map_selector).len();
    diag
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MapToSet, "cops/style/map_to_set");
}

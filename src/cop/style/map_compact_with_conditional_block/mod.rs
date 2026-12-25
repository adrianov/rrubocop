//! Style/MapCompactWithConditionalBlock — `select`/`reject` over
//! `map { … }.compact` and bare `filter_map { … }`.

mod blocks;
mod shapes;

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_bytes, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MapCompactWithConditionalBlock;

const MSG: &str = "Replace `{current}` with `{method}`.";

fn block_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| matches!(c.kind(), "block" | "do_block"))
}

struct Hit {
    start: usize,
    end: usize,
    msg: String,
    edit: (usize, usize, String),
}

fn detect<'a>(source: &SourceFile, node: Node<'a>) -> Option<Hit> {
    match call_method_name(source, node)? {
        b"compact" => compact_hit(source, node),
        b"filter_map" => filter_map_hit(source, node),
        _ => None,
    }
}

/// `x.map { |e| … }.compact` — receiver must be map/filter_map with a
/// conditional block, and compact must take no arguments.
fn compact_hit<'a>(source: &SourceFile, node: Node<'a>) -> Option<Hit> {
    let (inner, inner_method) = compact_source(source, node)?;
    let sel = method_node(inner)?;
    let m = shapes::match_block(source, inner)?;
    let current = current_text(inner_method);
    Some(build_hit(
        source,
        sel.start_byte(),
        node.end_byte(),
        &current,
        &m,
    ))
}

/// (map call, method name) under `.compact` — no args, map/filter_map only.
fn compact_source<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    if !argument_nodes(node).is_empty() {
        return None;
    }
    let inner = call_receiver(node)?;
    let inner_method = call_method_name(source, inner)?;
    matches!(inner_method, b"map" | b"filter_map").then(|| (inner, inner_method))
}

/// Current code text cited in the message.
fn current_text(inner_method: &[u8]) -> String {
    format!(
        "{} {{ ... }}.compact",
        String::from_utf8_lossy(inner_method)
    )
}

/// `x.filter_map { |e| … }` with a conditional body.
fn filter_map_hit<'a>(source: &SourceFile, node: Node<'a>) -> Option<Hit> {
    if block_of(node).is_none() {
        return None;
    }
    let sel = method_node(node)?;
    let m = shapes::match_block(source, node)?;
    Some(build_hit(
        source,
        sel.start_byte(),
        node.end_byte(),
        "filter_map { ... }",
        &m,
    ))
}

fn build_hit(
    source: &SourceFile,
    start: usize,
    end: usize,
    current: &str,
    m: &shapes::ConditionalBody<'_>,
) -> Hit {
    let method = if m.value_truthy { "select" } else { "reject" };
    let msg = MSG
        .replace("{current}", current)
        .replace("{method}", method);
    let edit_text = format!(
        "{method} {{ |{}| {} }}",
        String::from_utf8_lossy(node_bytes(source, m.arg)),
        m.cond_text,
    );
    Hit {
        start,
        end,
        msg,
        edit: (start, end, edit_text),
    }
}

impl Cop for MapCompactWithConditionalBlock {
    fn name(&self) -> &'static str {
        "Style/MapCompactWithConditionalBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"compact", b"filter_map"]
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
        let (line, col) = source.offset_to_line_col(hit.start);
        let mut diag = self.diagnostic(source, line, col, hit.msg);
        diag.correctable = true;
        diag.highlight_length = highlight_len(source, hit.start, hit.end);
        let (s, e, t) = &hit.edit;
        push_replace(&mut corrections, *s, *e, t.clone(), self.name());
        diag.corrected = true;
        diagnostics.push(diag);
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MapCompactWithConditionalBlock,
        "cops/style/map_compact_with_conditional_block"
    );
}

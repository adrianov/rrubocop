//! Rails/SelectMap — `select(:col).map(&:col)` can be `pluck(:col)`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/SelectMap.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SelectMap;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// Bytes of a literal string node (`None` when interpolated/special parts exist).
fn literal_string_bytes<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    if !kids.iter().all(|c| c.kind() == "string_content") {
        return None;
    }
    let mut out = Vec::new();
    for kid in kids {
        out.extend_from_slice(node_bytes(source, kid));
    }
    Some(out)
}

/// `map(&:col)` column name from the leading block argument.
fn map_column<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let args = argument_nodes(node);
    let first = args.first()?;
    if first.kind() != "block_argument" {
        return None;
    }
    let mut cur = first.walk();
    let symbol = first
        .named_children(&mut cur)
        .find(|c| matches!(c.kind(), "simple_symbol" | "symbol"))?;
    node_bytes(source, symbol).strip_prefix(b":")
}

/// `select(:col)` / `select('col')` candidate with a matching single argument.
fn select_matches_column(source: &SourceFile, candidate: Node<'_>, column: &[u8]) -> bool {
    let args = argument_nodes(candidate);
    if args.len() != 1 {
        return false;
    }
    let arg = args[0];
    match arg.kind() {
        "simple_symbol" | "symbol" => node_bytes(source, arg).strip_prefix(b":") == Some(column),
        "string" => literal_string_bytes(source, arg).as_deref() == Some(column),
        _ => false,
    }
}

fn find_select_node<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    column: &[u8],
) -> Option<Node<'a>> {
    if is_call_kind(node.kind())
        && call_method_name(source, node) == Some(b"select")
        && select_matches_column(source, node, column)
    {
        return Some(node);
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find_map(|c| find_select_node(source, c, column))
}

/// The `.` (or `&.`) operator child of a chained call.
fn chain_dot<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|c| {
        !c.is_named() && (*node_bytes(source, *c) == *b"." || *node_bytes(source, *c) == *b"&.")
    })
}

/// Start of the method identifier, falling back to the call start.
fn method_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method")
        .map(|m| m.start_byte())
        .unwrap_or(node.start_byte())
}

/// Method-name text of a call, defaulting to `map`.
fn call_name_text<'a>(source: &'a SourceFile, node: Node<'a>) -> String {
    String::from_utf8_lossy(
        node.child_by_field_name("method")
            .map(|m| node_bytes(source, m))
            .unwrap_or(b"map"),
    )
    .into_owned()
}

/// Message and `pluck(:col)` replacement text for the cop.
fn pluck_message(column: &[u8], map_name: &str) -> (String, String) {
    let column_str = String::from_utf8_lossy(column).into_owned();
    let preferred = format!("pluck(:{column_str})");
    let msg = format!("Use `{preferred}` instead of `select` with `{map_name}`.");
    (msg, preferred)
}

/// Edits: remove `select(:col)` and the dot, replace `map(&:col)` with `pluck`.
fn select_map_edits(
    source: &SourceFile,
    node: Node<'_>,
    select_node: Node<'_>,
    select_start: usize,
    map_start: usize,
    preferred: String,
) -> Vec<(usize, usize, String)> {
    let mut edits = vec![(select_start, select_node.end_byte(), String::new())];
    if let Some(dot) = chain_dot(source, node) {
        edits.push((dot.start_byte(), dot.end_byte(), String::new()));
    }
    let end = node.end_byte();
    edits.push((map_start, end, preferred));
    edits
}

fn select_map_hit(
    source: &SourceFile,
    node: Node<'_>,
    select_node: Node<'_>,
    column: &[u8],
) -> Option<Hit> {
    let select_start = method_start(select_node);
    let map_start = method_start(node);
    let map_name = call_name_text(source, node);
    let (msg, preferred) = pluck_message(column, &map_name);
    let mut hit = Hit::new(select_start, node.end_byte(), msg);
    hit.edits = select_map_edits(source, node, select_node, select_start, map_start, preferred);
    Some(hit)
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(column) = map_column(source, node) else {
        return;
    };
    let Some(select_node) = find_select_node(source, node, column) else {
        return;
    };
    let Some(hit) = select_map_hit(source, node, select_node, column) else {
        return;
    };
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for SelectMap {
    fn name(&self) -> &'static str {
        "Rails/SelectMap"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"map", b"collect"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SelectMap, "cops/rails/select_map");
}

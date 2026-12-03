//! Count / report helpers for CreateList.

use tree_sitter::Node;

use super::CreateList;
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text,
};
use crate::cop::Cop;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub(super) const MSG_CREATE_LIST: &str = "Prefer create_list.";

pub(super) fn int_lit(source: &SourceFile, node: Node<'_>) -> Option<i64> {
    (node.kind() == "integer")
        .then(|| node_text(source, node).replace('_', "").parse().ok())
        .flatten()
}

fn times_count(source: &SourceFile, call: Node<'_>) -> Option<i64> {
    (call_method_name(source, call)? == b"times")
        .then(|| int_lit(source, call_receiver(call)?))
        .flatten()
}

fn map_times_count(source: &SourceFile, call: Node<'_>) -> Option<i64> {
    let recv = call_receiver(call)?;
    (call_method_name(source, call)? == b"map" && call_method_name(source, recv)? == b"times")
        .then(|| int_lit(source, call_receiver(recv)?))
        .flatten()
}

fn array_new_count(source: &SourceFile, call: Node<'_>) -> Option<i64> {
    let recv = call_receiver(call)?;
    let is_array = matches!(recv.kind(), "constant" | "scope_resolution")
        && node_bytes(source, recv.child_by_field_name("name").unwrap_or(recv)) == b"Array";
    is_array
        .then(|| int_lit(source, *argument_nodes(call).first()?))
        .flatten()
}

pub(super) fn repeat_count(source: &SourceFile, call: Node<'_>) -> Option<i64> {
    times_count(source, call)
        .or_else(|| map_times_count(source, call))
        .or_else(|| array_new_count(source, call))
}

pub(super) fn push_range(
    cop: &CreateList,
    source: &SourceFile,
    start: usize,
    end: usize,
    msg: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    let shown = &source.as_bytes()[start..end];
    diag.highlight_length = shown
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(shown.len())
        .max(1);
    diagnostics.push(diag);
}

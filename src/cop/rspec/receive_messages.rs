//! RSpec/ReceiveMessages — merge multiple `receive` stubs with `receive_messages`.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_inner, group_stmts, is_group, is_hook, other_lines};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReceiveMessages;

type StubEntry = (usize, usize, Vec<u8>);

fn find_receive<'a>(source: &SourceFile, mut node: Node<'a>) -> Option<Node<'a>> {
    for _ in 0..8 {
        if call_method_name(source, node) == Some(b"receive") {
            return Some(node);
        }
        node = call_receiver(node)?;
    }
    None
}

fn receive_sym(source: &SourceFile, chain: Node<'_>) -> Option<Vec<u8>> {
    let receive = find_receive(source, chain)?;
    let sym = argument_nodes(receive).into_iter().next()?;
    Some(node_bytes(source, sym).to_vec())
}

fn allow_target<'a>(source: &SourceFile, stmt: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, stmt) != Some(b"to") {
        return None;
    }
    let allow = call_receiver(stmt)?;
    (call_method_name(source, allow) == Some(b"allow")).then_some(allow)
}

fn and_return_sym(source: &SourceFile, stmt: Node<'_>) -> Option<Vec<u8>> {
    let chain = argument_nodes(stmt).into_iter().next()?;
    if call_method_name(source, chain) != Some(b"and_return") {
        return None;
    }
    receive_sym(source, chain)
}

fn allow_stub(source: &SourceFile, stmt: Node<'_>) -> Option<(Vec<u8>, Vec<u8>)> {
    let allow = allow_target(source, stmt)?;
    let obj = argument_nodes(allow).into_iter().next()?;
    let sym = and_return_sym(source, stmt)?;
    Some((node_bytes(source, obj).to_vec(), sym))
}

fn unique_syms(items: &[StubEntry]) -> Vec<StubEntry> {
    let mut uniq = Vec::new();
    for item in items {
        if uniq.iter().all(|(_, _, s)| s != &item.2) {
            uniq.push(item.clone());
        }
    }
    uniq
}

fn stub_diag(
    source: &SourceFile,
    cop: &ReceiveMessages,
    start: usize,
    line: usize,
    lines: &[usize],
) -> Diagnostic {
    let (row, col) = source.offset_to_line_col(start);
    cop.diagnostic(
        source,
        row,
        col,
        format!(
            "Use `receive_messages` instead of multiple stubs on lines {}.",
            other_lines(lines, line).join(", ")
        ),
    )
}

fn report_obj_dupes(
    cop: &ReceiveMessages,
    source: &SourceFile,
    uniq: &[StubEntry],
    diagnostics: &mut Vec<Diagnostic>,
) {
    if uniq.len() < 2 {
        return;
    }
    let lines: Vec<_> = uniq.iter().map(|(_, l, _)| *l).collect();
    for &(start, line, _) in uniq.iter().skip(1) {
        diagnostics.push(stub_diag(source, cop, start, line, &lines));
    }
}

fn report_duplicates(
    source: &SourceFile,
    stmts: &[Node<'_>],
    cop: &ReceiveMessages,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut buckets: HashMap<Vec<u8>, Vec<StubEntry>> = HashMap::new();
    for stmt in stmts {
        let Some((obj, sym)) = allow_stub(source, *stmt) else {
            continue;
        };
        buckets.entry(obj).or_default().push((
            stmt.start_byte(),
            source.offset_to_line_col(stmt.start_byte()).0,
            sym,
        ));
    }
    for items in buckets.values() {
        report_obj_dupes(cop, source, &unique_syms(items), diagnostics);
    }
}

impl Cop for ReceiveMessages {
    fn name(&self) -> &'static str {
        "RSpec/ReceiveMessages"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !matches!(node.kind(), "do_block" | "block") {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        if !matches!(parent.kind(), "call" | "command") {
            return;
        }
        let method = bare_rspec_call(source, parent)
            .or_else(|| call_method_name(source, parent))
            .unwrap_or(b"");
        if !is_group(method) && !is_hook(method) {
            return;
        }
        let Some(body) = block_inner(node) else {
            return;
        };
        report_duplicates(source, &group_stmts(body), self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReceiveMessages, "cops/rspec/receive_messages");
}
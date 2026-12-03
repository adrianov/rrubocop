//! RSpec/RepeatedIncludeExample — duplicate shared-example includes.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, each_duplicate_line, group_stmts,
    is_group, method_loc,
};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedIncludeExample;

const INCLUDE: &[&[u8]] = &[
    b"include_examples",
    b"include_context",
    b"it_behaves_like",
    b"it_should_behave_like",
];

fn include_args_key(source: &SourceFile, stmt: Node<'_>) -> String {
    argument_nodes(stmt)
        .into_iter()
        .map(|a| format!("{:?}", node_bytes(source, a)))
        .collect::<Vec<_>>()
        .join(",")
}

fn include_label(source: &SourceFile, stmt: Node<'_>) -> String {
    let first = match argument_nodes(stmt).into_iter().next() {
        Some(a) => a,
        None => return include_args_key(source, stmt),
    };
    std::str::from_utf8(node_bytes(source, first))
        .ok()
        .and_then(|s| {
            s.strip_prefix('\'')
                .map(|t| t.strip_suffix('\'').unwrap_or(t).to_string())
        })
        .unwrap_or_else(|| format!("{:?}", node_bytes(source, first)))
}

fn include_key(source: &SourceFile, stmt: Node<'_>) -> Option<(String, String)> {
    let method = bare_rspec_call(source, stmt).or_else(|| call_method_name(source, stmt))?;
    if !INCLUDE.contains(&method) {
        return None;
    }
    let label = include_label(source, stmt);
    let key = format!("{method:?}\0{}", include_args_key(source, stmt));
    Some((key, label))
}

fn bucket_stmt<'a>(
    source: &SourceFile,
    stmt: Node<'a>,
) -> Option<(String, Node<'a>, usize, String)> {
    if !matches!(stmt.kind(), "call" | "command") {
        return None;
    }
    let (key, label) = include_key(source, stmt)?;
    Some((
        key,
        stmt,
        source.offset_to_line_col(stmt.start_byte()).0,
        label,
    ))
}

fn collect_includes<'a>(
    source: &SourceFile,
    body: Node<'a>,
) -> HashMap<String, Vec<(Node<'a>, usize, String)>> {
    let mut buckets: HashMap<String, Vec<(Node<'a>, usize, String)>> = HashMap::new();
    for stmt in group_stmts(body) {
        let Some((key, node, line, label)) = bucket_stmt(source, stmt) else {
            continue;
        };
        buckets.entry(key).or_default().push((node, line, label));
    }
    buckets
}

fn report_bucket(
    source: &SourceFile,
    items: &[(Node<'_>, usize, String)],
    cop: &RepeatedIncludeExample,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let flat: Vec<(Node<'_>, usize)> = items.iter().map(|(n, l, _)| (*n, *l)).collect();
    let label = items.first().map(|(_, _, l)| l.clone()).unwrap_or_default();
    each_duplicate_line(&flat, |stmt, _, other| {
        let (row, col) = method_loc(source, stmt);
        diagnostics.push(cop.diagnostic(
            source,
            row,
            col,
            format!(
                "Repeated include of shared_examples '{label}' on line(s) {}.",
                other.join(", ")
            ),
        ));
    });
}

fn scan_level(
    source: &SourceFile,
    group: Node<'_>,
    cop: &RepeatedIncludeExample,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    for items in collect_includes(source, body).values() {
        report_bucket(source, items, cop, diagnostics);
    }
    for stmt in group_stmts(body) {
        if bare_rspec_call(source, stmt).is_some_and(is_group) {
            scan_level(source, stmt, cop, diagnostics);
        }
    }
}

impl Cop for RepeatedIncludeExample {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedIncludeExample"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_group) {
            return;
        }
        scan_level(source, node, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RepeatedIncludeExample, "cops/rspec/repeated_include_example");
}
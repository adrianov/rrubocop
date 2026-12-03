//! RSpec/RepeatedExample — duplicate example bodies in a group.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_example, is_group,
    earliest_line, method_loc, metadata_key_from_call, other_lines, stmt_line,
};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExample;

fn body_text(source: &SourceFile, example: Node<'_>) -> Option<String> {
    let body = call_block(example)?.child_by_field_name("body")?;
    let bytes = source.as_bytes();
    std::str::from_utf8(&bytes[body.start_byte()..body.end_byte()])
        .ok()
        .map(str::to_string)
}

fn its_extra_key(source: &SourceFile, example: Node<'_>) -> String {
    if bare_rspec_call(source, example) != Some(b"its") {
        return String::new();
    }
    argument_nodes(example)
        .into_iter()
        .map(|a| format!("{:?}", node_bytes(source, a)))
        .collect::<Vec<_>>()
        .join(",")
}

fn example_key(source: &SourceFile, example: Node<'_>) -> Option<String> {
    let body = body_text(source, example)?;
    let meta = metadata_key_from_call(source, example);
    Some(format!("{body}\0{meta}\0{}", its_extra_key(source, example)))
}

fn report_bucket(
    source: &SourceFile,
    cop: &RepeatedExample,
    items: &[(Node<'_>, usize)],
    diagnostics: &mut Vec<Diagnostic>,
) {
    if items.len() < 2 {
        return;
    }
    let lines: Vec<_> = items.iter().map(|(_, l)| *l).collect();
    let first = earliest_line(&lines);
    for &(stmt, line) in items {
        if line == first {
            continue;
        }
        let (row, col) = method_loc(source, stmt);
        diagnostics.push(cop.diagnostic(
            source,
            row,
            col,
            format!(
                "Don't repeat examples within an example group. Repeated on line(s) {}.",
                other_lines(&lines, line).join(", ")
            ),
        ));
    }
}

fn collect_examples<'a>(
    source: &SourceFile,
    body: Node<'a>,
    buckets: &mut HashMap<String, Vec<(Node<'a>, usize)>>,
) {
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let method = bare_rspec_call(source, stmt).unwrap_or(b"");
        if is_group(method) {
            if let Some(inner) = call_block(stmt).and_then(block_body) {
                collect_examples(source, inner, buckets);
            }
            continue;
        }
        if !is_example(method) {
            continue;
        }
        let Some(key) = example_key(source, stmt) else {
            continue;
        };
        buckets
            .entry(key)
            .or_default()
            .push((stmt, stmt_line(source, stmt)));
    }
}

fn scan_group(
    source: &SourceFile,
    group: Node<'_>,
    cop: &RepeatedExample,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let mut buckets: HashMap<String, Vec<(Node<'_>, usize)>> = HashMap::new();
    collect_examples(source, body, &mut buckets);
    for items in buckets.values() {
        report_bucket(source, cop, items, diagnostics);
    }
}

impl Cop for RepeatedExample {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedExample"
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
        scan_group(source, node, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RepeatedExample, "cops/rspec/repeated_example");
}
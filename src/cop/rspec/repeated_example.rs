//! RSpec/RepeatedExample — duplicate example bodies in a group.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, each_duplicate_line, group_stmts,
    is_example, is_group, metadata_key_from_call, method_loc, stmt_line,
};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExample;

fn body_text(source: &SourceFile, example: Node<'_>) -> Option<String> {
    let body = call_block(example)?.child_by_field_name("body")?;
    std::str::from_utf8(&source.as_bytes()[body.start_byte()..body.end_byte()])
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
    each_duplicate_line(items, |stmt, _, other| {
        let (row, col) = method_loc(source, stmt);
        diagnostics.push(cop.diagnostic(
            source,
            row,
            col,
            format!(
                "Don't repeat examples within an example group. Repeated on line(s) {}.",
                other.join(", ")
            ),
        ));
    });
}

fn bucket_stmt<'a>(
    source: &SourceFile,
    stmt: Node<'a>,
) -> Option<(String, Node<'a>, usize)> {
    if !matches!(stmt.kind(), "call" | "command") {
        return None;
    }
    let method = bare_rspec_call(source, stmt).unwrap_or(b"");
    if is_group(method) {
        return None;
    }
    if !is_example(method) {
        return None;
    }
    Some((
        example_key(source, stmt)?,
        stmt,
        stmt_line(source, stmt),
    ))
}

fn collect_examples<'a>(
    source: &SourceFile,
    body: Node<'a>,
    buckets: &mut HashMap<String, Vec<(Node<'a>, usize)>>,
) {
    for stmt in group_stmts(body) {
        // Only examples directly in this group — nested groups are scanned
        // when the walker visits them (RuboCop compares within one group).
        if bare_rspec_call(source, stmt).is_some_and(is_group) {
            continue;
        }
        let Some((key, node, line)) = bucket_stmt(source, stmt) else {
            continue;
        };
        buckets.entry(key).or_default().push((node, line));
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
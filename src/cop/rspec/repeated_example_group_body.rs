//! RSpec/RepeatedExampleGroupBody — duplicate nested group bodies.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, earliest_line, group_stmts, is_group,
    metadata_key_from_call, method_loc, other_lines, stmt_line,
};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExampleGroupBody;

fn body_key(source: &SourceFile, group: Node<'_>) -> Option<String> {
    let inner = call_block(group)?.child_by_field_name("body")?;
    let text =
        std::str::from_utf8(&source.as_bytes()[inner.start_byte()..inner.end_byte()]).ok()?;
    let const_arg = argument_nodes(group)
        .into_iter()
        .next()
        .filter(|a| a.kind() == "constant")
        .map(|a| format!("{:?}", node_bytes(source, a)))
        .unwrap_or_default();
    Some(format!(
        "{text}\0{}\0{const_arg}",
        metadata_key_from_call(source, group)
    ))
}

fn non_const_groups<'a>(items: &[(Node<'a>, usize)]) -> Vec<(Node<'a>, usize)> {
    items
        .iter()
        .copied()
        .filter(|(stmt, _)| {
            argument_nodes(*stmt)
                .into_iter()
                .next()
                .is_none_or(|a| a.kind() != "constant")
        })
        .collect()
}

fn bucket_group_stmt<'a>(
    source: &SourceFile,
    stmt: Node<'a>,
) -> Option<(String, Node<'a>, usize)> {
    if !matches!(stmt.kind(), "call" | "command") {
        return None;
    }
    if !bare_rspec_call(source, stmt).is_some_and(is_group) || call_block(stmt).is_none() {
        return None;
    }
    Some((body_key(source, stmt)?, stmt, stmt_line(source, stmt)))
}

fn collect_group_bodies<'a>(
    source: &SourceFile,
    body: Node<'a>,
) -> HashMap<String, Vec<(Node<'a>, usize)>> {
    let mut buckets: HashMap<String, Vec<(Node<'a>, usize)>> = HashMap::new();
    for stmt in group_stmts(body) {
        let Some((key, node, line)) = bucket_group_stmt(source, stmt) else {
            continue;
        };
        buckets.entry(key).or_default().push((node, line));
    }
    buckets
}

fn report_dupes(
    source: &SourceFile,
    cop: &RepeatedExampleGroupBody,
    filtered: &[(Node<'_>, usize)],
    diagnostics: &mut Vec<Diagnostic>,
) {
    if filtered.len() < 2 {
        return;
    }
    let lines: Vec<_> = filtered.iter().map(|(_, l)| *l).collect();
    let first = earliest_line(&lines);
    for &(stmt, line) in filtered {
        if line == first {
            continue;
        }
        let (row, col) = method_loc(source, stmt);
        let group = std::str::from_utf8(bare_rspec_call(source, stmt).unwrap_or(b"describe"))
            .unwrap_or("describe");
        diagnostics.push(cop.diagnostic(
            source,
            row,
            col,
            format!(
                "Repeated {group} block body on line(s) {}.",
                other_lines(&lines, line).join(", ")
            ),
        ));
    }
}

fn scan_level(
    source: &SourceFile,
    parent: Node<'_>,
    cop: &RepeatedExampleGroupBody,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(parent).and_then(block_body) else {
        return;
    };
    for items in collect_group_bodies(source, body).values() {
        report_dupes(source, cop, &non_const_groups(items), diagnostics);
    }
    for stmt in group_stmts(body) {
        if bare_rspec_call(source, stmt).is_some_and(is_group) {
            scan_level(source, stmt, cop, diagnostics);
        }
    }
}

impl Cop for RepeatedExampleGroupBody {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedExampleGroupBody"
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
        if bare_rspec_call(source, node).is_some_and(is_group) {
            scan_level(source, node, self, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RepeatedExampleGroupBody,
        "cops/rspec/repeated_example_group_body"
    );
}

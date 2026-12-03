//! RSpec/RepeatedIncludeExample — duplicate shared-example includes.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group};
use crate::cop::shared::{argument_nodes, call_method_name, method_node, node_bytes};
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

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn include_key(source: &SourceFile, stmt: Node<'_>) -> Option<(String, String)> {
    let method = bare_rspec_call(source, stmt)
        .or_else(|| call_method_name(source, stmt))?;
    if !INCLUDE.contains(&method) {
        return None;
    }
    let args: Vec<_> = argument_nodes(stmt)
        .into_iter()
        .map(|a| format!("{:?}", node_bytes(source, a)))
        .collect();
    let display = std::str::from_utf8(node_bytes(source, *argument_nodes(stmt).first()?))
        .ok()
        .and_then(|s| s.strip_prefix('\'').map(|t| t.strip_suffix('\'').unwrap_or(t).to_string()))
        .unwrap_or_else(|| args.first().cloned().unwrap_or_default());
    Some((format!("{method:?}\0{}", args.join(",")), display))
}

fn scan_group(source: &SourceFile, group: Node<'_>, cop: &RepeatedIncludeExample, diagnostics: &mut Vec<Diagnostic>) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let mut buckets: std::collections::HashMap<String, Vec<(Node<'_>, usize, String)>> =
        std::collections::HashMap::new();
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        if bare_rspec_call(source, stmt).is_some_and(is_group) {
            scan_group(source, stmt, cop, diagnostics);
        }
        let Some((key, label)) = include_key(source, stmt) else {
            continue;
        };
        let line = source.offset_to_line_col(stmt.start_byte()).0;
        buckets.entry(key).or_default().push((stmt, line, label));
    }
    for items in buckets.values() {
        if items.len() < 2 {
            continue;
        }
        let lines: Vec<_> = items.iter().map(|(_, l, _)| *l).collect();
        let label = items[0].2.clone();
        let first_line = *lines.iter().min().unwrap_or(&0);
        for (stmt, line, _) in items {
            if *line == first_line {
                continue;
            }
            let other: Vec<_> = lines.iter().filter(|l| **l != *line).map(|l| l.to_string()).collect();
            let meth = method_node(*stmt).unwrap_or(*stmt);
            let (row, col) = source.offset_to_line_col(meth.start_byte());
            diagnostics.push(cop.diagnostic(
                source,
                row,
                col,
                format!(
                    "Repeated include of shared_examples '{label}' on line(s) {}.",
                    other.join(", ")
                ),
            ));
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
        scan_group(source, node, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RepeatedIncludeExample, "cops/rspec/repeated_include_example");
}
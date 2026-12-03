//! RSpec/RepeatedExampleGroupBody — duplicate nested group bodies.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group};
use crate::cop::rspec::metadata_args;
use crate::cop::shared::{argument_nodes, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExampleGroupBody;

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

fn body_key(source: &SourceFile, group: Node<'_>) -> Option<String> {
    let inner = call_block(group)?.child_by_field_name("body")?;
    let bytes = source.as_bytes();
    let text = std::str::from_utf8(&bytes[inner.start_byte()..inner.end_byte()]).ok()?;
    let meta = metadata_args::from_call(source, group).map(|m| {
        m.symbols
            .iter()
            .map(|s| format!("{:?}", node_bytes(source, *s)))
            .collect::<Vec<_>>()
            .join(",")
    }).unwrap_or_default();
    let const_arg = argument_nodes(group)
        .into_iter()
        .next()
        .filter(|a| a.kind() == "constant")
        .map(|a| format!("{:?}", node_bytes(source, a)))
        .unwrap_or_default();
    Some(format!("{text}\0{meta}\0{const_arg}"))
}

fn scan_parent(source: &SourceFile, parent: Node<'_>, cop: &RepeatedExampleGroupBody, diagnostics: &mut Vec<Diagnostic>) {
    let Some(body) = call_block(parent).and_then(block_body) else {
        return;
    };
    let mut buckets: std::collections::HashMap<String, Vec<(Node<'_>, usize)>> =
        std::collections::HashMap::new();
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        if !bare_rspec_call(source, stmt).is_some_and(is_group) || call_block(stmt).is_none() {
            continue;
        }
        let Some(key) = body_key(source, stmt) else {
            continue;
        };
        let line = source.offset_to_line_col(stmt.start_byte()).0;
        buckets.entry(key).or_default().push((stmt, line));
    }
    for items in buckets.values() {
        if items.len() < 2 {
            continue;
        }
        let filtered: Vec<_> = items
            .iter()
            .copied()
            .filter(|(stmt, _)| {
                argument_nodes(*stmt)
                    .into_iter()
                    .next()
                    .is_none_or(|a| a.kind() != "constant")
            })
            .collect();
        if filtered.len() < 2 {
            continue;
        }
        let lines: Vec<_> = filtered.iter().map(|(_, l)| *l).collect();
        let first_line = *lines.iter().min().unwrap_or(&0);
        for (stmt, line) in filtered {
            if line == first_line {
                continue;
            }
            let other: Vec<_> = lines.iter().filter(|l| **l != line).map(|l| l.to_string()).collect();
            let meth = method_node(stmt).unwrap_or(stmt);
            let (row, col) = source.offset_to_line_col(meth.start_byte());
            let group = std::str::from_utf8(bare_rspec_call(source, stmt).unwrap_or(b"describe")).unwrap_or("describe");
            diagnostics.push(cop.diagnostic(
                source,
                row,
                col,
                format!("Repeated {group} block body on line(s) {}.", other.join(", ")),
            ));
        }
    }
    for stmt in group_stmts(body) {
        if bare_rspec_call(source, stmt).is_some_and(is_group) {
            scan_parent(source, stmt, cop, diagnostics);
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
        if !bare_rspec_call(source, node).is_some_and(is_group) {
            return;
        }
        scan_parent(source, node, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RepeatedExampleGroupBody, "cops/rspec/repeated_example_group_body");
}
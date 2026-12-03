//! RSpec/RepeatedExampleGroupDescription — duplicate nested group titles.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group, string_lit_text,
    top_level_groups,
};
use crate::cop::rspec::metadata_args;
use crate::cop::shared::{argument_nodes, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExampleGroupDescription;

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|c| c.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn desc_key(source: &SourceFile, group: Node<'_>) -> Option<String> {
    let first = argument_nodes(group).into_iter().next()?;
    let text = string_lit_text(source, first)
        .map(str::to_string)
        .or_else(|| {
            let b = node_bytes(source, first);
            std::str::from_utf8(b.strip_prefix(b":").unwrap_or(b))
                .ok()
                .map(str::to_string)
        })?;
    let meta = metadata_args::from_call(source, group)
        .map(|m| {
            m.symbols
                .iter()
                .map(|s| format!("{:?}", node_bytes(source, *s)))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    Some(format!("{text}\0{meta}"))
}

fn report_dupes(
    source: &SourceFile,
    groups: &[Node<'_>],
    cop: &RepeatedExampleGroupDescription,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut buckets: std::collections::HashMap<String, Vec<(Node<'_>, usize)>> =
        std::collections::HashMap::new();
    for &group in groups {
        if call_block(group).is_none() {
            continue;
        }
        let Some(key) = desc_key(source, group) else {
            continue;
        };
        let line = source.offset_to_line_col(group.start_byte()).0;
        buckets.entry(key).or_default().push((group, line));
    }
    for items in buckets.values() {
        if items.len() < 2 {
            continue;
        }
        let lines: Vec<_> = items.iter().map(|(_, l)| *l).collect();
        let first_line = *lines.iter().min().unwrap_or(&0);
        for &(stmt, line) in items {
            if line == first_line {
                continue;
            }
            let other: Vec<_> = lines
                .iter()
                .filter(|l| **l != line)
                .map(|l| l.to_string())
                .collect();
            let meth = method_node(stmt).unwrap_or(stmt);
            let (row, col) = source.offset_to_line_col(meth.start_byte());
            let group = std::str::from_utf8(
                bare_rspec_call(source, stmt).unwrap_or(b"describe"),
            )
            .unwrap_or("describe");
            diagnostics.push(cop.diagnostic(
                source,
                row,
                col,
                format!("Repeated {group} block description on line(s) {}.", other.join(", ")),
            ));
        }
    }
}

fn nested_group_calls<'a>(source: &SourceFile, body: Node<'a>) -> Vec<Node<'a>> {
    group_stmts(body)
        .into_iter()
        .filter(|s| {
            matches!(s.kind(), "call" | "command") && bare_rspec_call(source, *s).is_some_and(is_group)
        })
        .collect()
}

fn scan_nested(
    source: &SourceFile,
    parent: Node<'_>,
    cop: &RepeatedExampleGroupDescription,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(parent).and_then(block_body) else {
        return;
    };
    let kids = nested_group_calls(source, body);
    report_dupes(source, &kids, cop, diagnostics);
    for kid in kids {
        scan_nested(source, kid, cop, diagnostics);
    }
}

impl Cop for RepeatedExampleGroupDescription {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedExampleGroupDescription"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["program"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if node.kind() != "program" {
            return;
        }
        let tops = top_level_groups(source, node);
        report_dupes(source, &tops, self, diagnostics);
        for g in tops {
            scan_nested(source, g, self, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RepeatedExampleGroupDescription,
        "cops/rspec/repeated_example_group_description"
    );
}

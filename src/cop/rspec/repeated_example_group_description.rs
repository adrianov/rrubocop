//! RSpec/RepeatedExampleGroupDescription — duplicate nested group titles.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, each_duplicate_line, group_stmts,
    is_group, metadata_key_from_call, method_loc, string_lit_text, top_level_groups,
};
use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedExampleGroupDescription;

fn desc_text(source: &SourceFile, group: Node<'_>) -> Option<String> {
    let first = argument_nodes(group).into_iter().next()?;
    string_lit_text(source, first).map(str::to_string).or_else(|| {
        let b = node_bytes(source, first);
        std::str::from_utf8(b.strip_prefix(b":").unwrap_or(b))
            .ok()
            .map(str::to_string)
    })
}

fn desc_key(source: &SourceFile, group: Node<'_>) -> Option<String> {
    Some(format!(
        "{}\0{}",
        desc_text(source, group)?,
        metadata_key_from_call(source, group)
    ))
}

fn bucket_group<'a>(
    source: &SourceFile,
    group: Node<'a>,
) -> Option<(String, Node<'a>, usize)> {
    if call_block(group).is_none() {
        return None;
    }
    Some((
        desc_key(source, group)?,
        group,
        source.offset_to_line_col(group.start_byte()).0,
    ))
}

fn collect_buckets<'a>(
    source: &SourceFile,
    groups: &[Node<'a>],
) -> HashMap<String, Vec<(Node<'a>, usize)>> {
    let mut buckets: HashMap<String, Vec<(Node<'_>, usize)>> = HashMap::new();
    for &group in groups {
        let Some((key, node, line)) = bucket_group(source, group) else {
            continue;
        };
        buckets.entry(key).or_default().push((node, line));
    }
    buckets
}

fn report_dupes(
    source: &SourceFile,
    groups: &[Node<'_>],
    cop: &RepeatedExampleGroupDescription,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for items in collect_buckets(source, groups).values() {
        each_duplicate_line(items, |stmt, _, other| {
            let (row, col) = method_loc(source, stmt);
            let group = std::str::from_utf8(bare_rspec_call(source, stmt).unwrap_or(b"describe"))
                .unwrap_or("describe");
            diagnostics.push(cop.diagnostic(
                source,
                row,
                col,
                format!("Repeated {group} block description on line(s) {}.", other.join(", ")),
            ));
        });
    }
}

fn nested_group_calls<'a>(source: &SourceFile, body: Node<'a>) -> Vec<Node<'a>> {
    group_stmts(body)
        .into_iter()
        .filter(|s| {
            matches!(s.kind(), "call" | "command")
                && bare_rspec_call(source, *s).is_some_and(is_group)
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
    report_dupes(source, &nested_group_calls(source, body), cop, diagnostics);
    for kid in nested_group_calls(source, body) {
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
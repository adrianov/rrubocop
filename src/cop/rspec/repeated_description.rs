//! RSpec/RepeatedDescription — duplicate example descriptions in a group.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_example, is_group,
    metadata_key_from_call, method_loc, stmt_line, string_lit_text,
};
use crate::cop::shared::{argument_nodes, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RepeatedDescription;

const MSG: &str = "Don't repeat descriptions within an example group.";

fn desc_text(source: &SourceFile, first_arg: Node<'_>) -> Option<String> {
    string_lit_text(source, first_arg)
        .map(str::to_string)
        .or_else(|| {
            let b = node_bytes(source, first_arg);
            std::str::from_utf8(b.strip_prefix(b":").unwrap_or(b))
                .ok()
                .map(str::to_string)
        })
}

fn desc_key(source: &SourceFile, example: Node<'_>) -> Option<String> {
    if bare_rspec_call(source, example) == Some(b"its") {
        return None;
    }
    let first = argument_nodes(example).into_iter().next()?;
    let text = desc_text(source, first)?;
    Some(format!("{text}\0{}", metadata_key_from_call(source, example)))
}

fn report_repeat(
    source: &SourceFile,
    cop: &RepeatedDescription,
    stmt: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let meth = method_node(stmt).unwrap_or(stmt);
    let (row, col) = method_loc(source, stmt);
    let mut diag = cop.diagnostic(source, row, col, MSG.into());
    diag.highlight_length = stmt.end_byte().saturating_sub(meth.start_byte()).max(1);
    diagnostics.push(diag);
}

fn visit_example(
    source: &SourceFile,
    stmt: Node<'_>,
    cop: &RepeatedDescription,
    seen: &mut HashMap<String, usize>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !bare_rspec_call(source, stmt).is_some_and(is_example) || call_block(stmt).is_none() {
        return;
    }
    let Some(key) = desc_key(source, stmt) else {
        return;
    };
    if seen.contains_key(&key) {
        report_repeat(source, cop, stmt, diagnostics);
        return;
    }
    seen.insert(key, stmt_line(source, stmt));
}

fn visit_stmt(
    source: &SourceFile,
    stmt: Node<'_>,
    cop: &RepeatedDescription,
    seen: &mut HashMap<String, usize>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !matches!(stmt.kind(), "call" | "command") {
        return;
    }
    if bare_rspec_call(source, stmt).is_some_and(is_group) {
        scan_group(source, stmt, cop, diagnostics);
        return;
    }
    visit_example(source, stmt, cop, seen, diagnostics);
}

fn scan_group(
    source: &SourceFile,
    group: Node<'_>,
    cop: &RepeatedDescription,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(body) = call_block(group).and_then(block_body) else {
        return;
    };
    let mut seen: HashMap<String, usize> = HashMap::new();
    for stmt in group_stmts(body) {
        visit_stmt(source, stmt, cop, &mut seen, diagnostics);
    }
}

impl Cop for RepeatedDescription {
    fn name(&self) -> &'static str {
        "RSpec/RepeatedDescription"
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
    crate::cop_fixture_tests!(RepeatedDescription, "cops/rspec/repeated_description");
}
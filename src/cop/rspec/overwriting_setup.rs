//! RSpec/OverwritingSetup — duplicate let/subject names.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, first_sym_arg, group_stmts, is_group,
    is_let_helper, is_subject_helper, method_loc,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct OverwritingSetup;

fn setup_name(source: &SourceFile, call: Node<'_>) -> Option<Vec<u8>> {
    let method = bare_rspec_call(source, call)?;
    if !(is_let_helper(method) || is_subject_helper(method)) {
        return None;
    }
    first_sym_arg(source, call)
        .map(|s| s.to_vec())
        .or_else(|| is_subject_helper(method).then(|| b"subject".to_vec()))
}

fn report_dup(
    source: &SourceFile,
    cop: &OverwritingSetup,
    stmt: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = method_loc(source, stmt);
    let label = String::from_utf8_lossy(name);
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!("`{label}` is already defined."),
    ));
}

fn scan_setups(
    source: &SourceFile,
    body: Node<'_>,
    cop: &OverwritingSetup,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut seen = HashSet::new();
    for stmt in group_stmts(body) {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let Some(name) = setup_name(source, stmt) else {
            continue;
        };
        if !seen.insert(name.clone()) {
            report_dup(source, cop, stmt, &name, diagnostics);
        }
    }
}

impl Cop for OverwritingSetup {
    fn name(&self) -> &'static str {
        "RSpec/OverwritingSetup"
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
        let Some(body) = call_block(node).and_then(block_body) else {
            return;
        };
        scan_setups(source, body, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OverwritingSetup, "cops/rspec/overwriting_setup");
}

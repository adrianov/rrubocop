//! RSpec/HooksBeforeExamples — hooks must precede examples in a group.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, first_example_index, group_stmts,
    is_group, is_hook, method_loc,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HooksBeforeExamples;

fn report_late_hook(
    source: &SourceFile,
    cop: &HooksBeforeExamples,
    stmt: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = method_loc(source, stmt);
    let hook = std::str::from_utf8(name).unwrap_or("before");
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!("Move `{hook}` above the examples in the group."),
    ));
}

fn check_body(
    source: &SourceFile,
    body: Node<'_>,
    cop: &HooksBeforeExamples,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let stmts = group_stmts(body);
    let Some(pos) = first_example_index(source, &stmts) else {
        return;
    };
    for stmt in &stmts[pos + 1..] {
        let Some(name) = bare_rspec_call(source, *stmt).filter(|n| is_hook(n)) else {
            continue;
        };
        report_late_hook(source, cop, *stmt, name, diagnostics);
    }
}

impl Cop for HooksBeforeExamples {
    fn name(&self) -> &'static str {
        "RSpec/HooksBeforeExamples"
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
        check_body(source, body, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HooksBeforeExamples, "cops/rspec/hooks_before_examples");
}
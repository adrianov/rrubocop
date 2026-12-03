//! RSpec/LetBeforeExamples — `let` must precede examples in a group.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_group, method_loc,
};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct LetBeforeExamples;

fn bare_example_stmt(source: &SourceFile, stmt: Node<'_>) -> bool {
    call_receiver(stmt).is_none()
        && call_method_name(source, stmt)
            .is_some_and(|n| crate::cop::rspec::helpers::is_example(n) || is_group(n))
}

fn example_boundary(source: &SourceFile, stmt: Node<'_>) -> bool {
    if !matches!(stmt.kind(), "call" | "command") {
        return false;
    }
    if bare_example_stmt(source, stmt) {
        return call_block(stmt).is_some();
    }
    crate::cop::rspec::helpers::example_boundary(source, stmt)
}

fn first_example(stmts: &[Node<'_>], source: &SourceFile) -> Option<usize> {
    stmts.iter().position(|s| example_boundary(source, *s))
}

fn report_late_let(
    source: &SourceFile,
    cop: &LetBeforeExamples,
    stmt: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = method_loc(source, stmt);
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        "Move `let` before the examples in the group.".into(),
    ));
}

fn scan_after_examples(
    source: &SourceFile,
    cop: &LetBeforeExamples,
    stmts: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for stmt in stmts {
        if !matches!(stmt.kind(), "call" | "command") {
            continue;
        }
        let Some(name) = call_method_name(source, *stmt) else {
            continue;
        };
        if matches!(name, b"let" | b"let!") {
            report_late_let(source, cop, *stmt, diagnostics);
        }
    }
}

fn check_body(
    source: &SourceFile,
    body: Node<'_>,
    cop: &LetBeforeExamples,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let stmts = group_stmts(body);
    let Some(pos) = first_example(&stmts, source) else {
        return;
    };
    scan_after_examples(source, cop, &stmts[pos + 1..], diagnostics);
}

impl Cop for LetBeforeExamples {
    fn name(&self) -> &'static str {
        "RSpec/LetBeforeExamples"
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
    crate::cop_fixture_tests!(LetBeforeExamples, "cops/rspec/let_before_examples");
}
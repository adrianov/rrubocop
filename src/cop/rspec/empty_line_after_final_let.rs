//! RSpec/EmptyLineAfterFinalLet — blank line after last let.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, has_blank_or_end_after,
    is_group, method_loc,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyLineAfterFinalLet;

fn is_let(source: &SourceFile, stmt: Node<'_>) -> bool {
    matches!(stmt.kind(), "call" | "command")
        && bare_rspec_call(source, stmt)
            .or_else(|| call_method_name(source, stmt))
            .is_some_and(|n| matches!(n, b"let" | b"let!"))
}

fn final_let<'a>(source: &SourceFile, stmts: &[Node<'a>]) -> Option<Node<'a>> {
    stmts.iter().rev().find(|s| is_let(source, **s)).copied()
}

fn let_label(source: &SourceFile, stmt: Node<'_>) -> &'static str {
    match bare_rspec_call(source, stmt) {
        Some(b"let!") => "let!",
        _ => "let",
    }
}

fn report_blank(
    cop: &EmptyLineAfterFinalLet,
    source: &SourceFile,
    final_let: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let end = call_block(final_let).unwrap_or(final_let);
    if has_blank_or_end_after(source, end) {
        return;
    }
    let (line, col) = method_loc(source, final_let);
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Add an empty line after the last `{}`.", let_label(source, final_let)),
    );
    if push_replace(corrections, end.end_byte(), end.end_byte(), "\n", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for EmptyLineAfterFinalLet {
    fn name(&self) -> &'static str {
        "RSpec/EmptyLineAfterFinalLet"
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn supports_autocorrect(&self) -> bool {
        true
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
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_group) {
            return;
        }
        let Some(body) = call_block(node).and_then(block_body) else {
            return;
        };
        let Some(final_let) = final_let(source, &group_stmts(body)) else {
            return;
        };
        report_blank(self, source, final_let, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterFinalLet, "cops/rspec/empty_line_after_final_let");
}

//! RSpec/ScatteredLet — group let/let! together.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_group, method_loc,
};
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ScatteredLet;
const MSG: &str = "Group all let/let! blocks in the example group together.";

fn is_let(source: &SourceFile, stmt: Node<'_>) -> bool {
    matches!(stmt.kind(), "call" | "command")
        && bare_rspec_call(source, stmt)
            .or_else(|| call_method_name(source, stmt))
            .is_some_and(|n| matches!(n, b"let" | b"let!"))
}

fn let_indices(source: &SourceFile, stmts: &[Node<'_>]) -> Vec<usize> {
    stmts
        .iter()
        .enumerate()
        .filter(|(_, s)| is_let(source, **s))
        .map(|(i, _)| i)
        .collect()
}

fn report_scattered(
    source: &SourceFile,
    cop: &ScatteredLet,
    stmts: &[Node<'_>],
    let_idxs: &[usize],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let first = let_idxs[0];
    for (k, &idx) in let_idxs.iter().enumerate() {
        if idx == first + k {
            continue;
        }
        let (line, col) = method_loc(source, stmts[idx]);
        diagnostics.push(cop.diagnostic(source, line, col, MSG.into()));
    }
}

impl Cop for ScatteredLet {
    fn name(&self) -> &'static str {
        "RSpec/ScatteredLet"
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
        let stmts = group_stmts(body);
        let let_idxs = let_indices(source, &stmts);
        if let_idxs.len() < 2 {
            return;
        }
        report_scattered(source, self, &stmts, &let_idxs, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ScatteredLet, "cops/rspec/scattered_let");
}
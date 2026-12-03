//! RSpec/ScatteredLet — group let/let! together.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group,
};
use crate::cop::shared::{call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ScatteredLet;
const MSG: &str = "Group all let/let! blocks in the example group together.";

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur).filter(|c| c.kind() != "comment").collect()
    } else {
        vec![body]
    }
}

fn is_let(source: &SourceFile, stmt: Node<'_>) -> bool {
    matches!(stmt.kind(), "call" | "command")
        && bare_rspec_call(source, stmt)
            .or_else(|| call_method_name(source, stmt))
            .is_some_and(|n| matches!(n, b"let" | b"let!"))
}

impl Cop for ScatteredLet {
    fn name(&self) -> &'static str { "RSpec/ScatteredLet" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_group) { return; }
        let Some(body) = call_block(node).and_then(block_body) else { return; };
        let stmts = group_stmts(body);
        let let_idxs: Vec<_> = stmts.iter().enumerate().filter(|(_, s)| is_let(source, **s)).map(|(i, _)| i).collect();
        if let_idxs.len() < 2 { return; }
        let first = let_idxs[0];
        for (k, &idx) in let_idxs.iter().enumerate() {
            if idx != first + k {
                let stmt = stmts[idx];
                let meth = method_node(stmt).unwrap_or(stmt);
                let (line, col) = source.offset_to_line_col(meth.start_byte());
                diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ScatteredLet, "cops/rspec/scattered_let");
}

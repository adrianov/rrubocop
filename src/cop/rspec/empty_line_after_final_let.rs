//! RSpec/EmptyLineAfterFinalLet — blank line after last let.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, has_blank_or_end_after, is_group,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyLineAfterFinalLet;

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

impl Cop for EmptyLineAfterFinalLet {
    fn name(&self) -> &'static str { "RSpec/EmptyLineAfterFinalLet" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn supports_autocorrect(&self) -> bool { true }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(is_group) { return; }
        let Some(body) = call_block(node).and_then(block_body) else { return; };
        let stmts = group_stmts(body);
        let Some(final_let) = stmts.iter().rev().find(|s| is_let(source, **s)).copied() else {
            return;
        };
        let end = call_block(final_let).unwrap_or(final_let);
        if has_blank_or_end_after(source, end) { return; }
        let name = bare_rspec_call(source, final_let).unwrap_or(b"let");
        let insert_at = end.end_byte();
        let (line, col) = source.offset_to_line_col(final_let.start_byte());
        let let_name = std::str::from_utf8(name).unwrap_or("let");
        let mut diag = self.diagnostic(
            source, line, col,
            format!("Add an empty line after the last `{let_name}`."),
        );
        if push_replace(&mut corrections, insert_at, insert_at, "\n", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterFinalLet, "cops/rspec/empty_line_after_final_let");
}

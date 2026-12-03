//! RSpec/RedundantAround — `around` that only calls `run`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, block_body, call_block};
use crate::cop::shared::{call_method_name, call_receiver, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantAround;
const MSG: &str = "Remove redundant `around` hook.";

fn body_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements") {
        let mut cur = body.walk();
        body.named_children(&mut cur).filter(|c| c.kind() != "comment").collect()
    } else {
        vec![body]
    }
}

fn is_example_run(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"run")
        && call_receiver(node).is_some_and(|r| r.kind() == "identifier")
}

fn redundant_around_block(source: &SourceFile, block: Node<'_>) -> bool {
    let Some(call) = block.parent().filter(|p| matches!(p.kind(), "call" | "command")) else {
        return false;
    };
    if bare_rspec_call(source, call) != Some(b"around") { return false; }
    let Some(body) = block_body(block) else { return false; };
    let stmts = body_stmts(body);
    stmts.len() == 1 && is_example_run(source, stmts[0])
}

fn remove_node(
    source: &SourceFile,
    start: usize,
    end: usize,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop: &'static str,
) -> bool {
    let bytes = source.as_bytes();
    let mut lo = start;
    while lo > 0 && bytes[lo - 1] != b'\n' { lo -= 1; }
    let mut hi = end;
    while hi < bytes.len() && bytes[hi] != b'\n' { hi += 1; }
    if hi < bytes.len() { hi += 1; }
    push_replace(corrections, lo, hi, "", cop)
}

impl Cop for RedundantAround {
    fn name(&self) -> &'static str { "RSpec/RedundantAround" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["do_block", "block"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !redundant_around_block(source, node) { return; }
        let span = node.parent().unwrap_or(node);
        let (line, col) = source.offset_to_line_col(method_node(span).unwrap_or(span).start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if remove_node(source, span.start_byte(), span.end_byte(), &mut corrections, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
        let _ = call_block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantAround, "cops/rspec/redundant_around");
}

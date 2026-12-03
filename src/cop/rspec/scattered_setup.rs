//! RSpec/ScatteredSetup — unify multiple before/after hooks.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, group_stmts, is_group, method_loc,
};
use crate::cop::shared::{call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ScatteredSetup;

fn hook_name<'a>(source: &'a SourceFile, stmt: Node<'_>) -> Option<&'a [u8]> {
    if !matches!(stmt.kind(), "call" | "command") {
        return None;
    }
    bare_rspec_call(source, stmt)
        .or_else(|| call_method_name(source, stmt))
        .filter(|n| *n == b"before" || *n == b"after")
}

fn report_hook_dupes(
    source: &SourceFile,
    cop: &ScatteredSetup,
    hook: &[u8],
    hooks: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    if hooks.len() < 2 {
        return;
    }
    let lines: Vec<_> = hooks
        .iter()
        .map(|h| source.offset_to_line_col(h.start_byte()).0)
        .collect();
    let name = std::str::from_utf8(hook).unwrap_or("before");
    for (i, h) in hooks.iter().enumerate().skip(1) {
        let others: Vec<_> = lines
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, l)| l.to_string())
            .collect();
        let (line, col) = method_loc(source, *h);
        let _ = method_node(*h);
        diagnostics.push(cop.diagnostic(
            source,
            line,
            col,
            format!(
                "Do not define multiple `{name}` hooks in the same example group (also defined on line {}).",
                others.join(", ")
            ),
        ));
    }
}

fn check_body(
    source: &SourceFile,
    cop: &ScatteredSetup,
    body: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let stmts = group_stmts(body);
    for hook in [b"before" as &[u8], b"after"] {
        let hooks: Vec<_> = stmts
            .iter()
            .copied()
            .filter(|s| hook_name(source, *s) == Some(hook))
            .collect();
        report_hook_dupes(source, cop, hook, &hooks, diagnostics);
    }
}

impl Cop for ScatteredSetup {
    fn name(&self) -> &'static str {
        "RSpec/ScatteredSetup"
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
        check_body(source, self, body, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ScatteredSetup, "cops/rspec/scattered_setup");
}
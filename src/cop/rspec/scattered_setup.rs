//! RSpec/ScatteredSetup — unify multiple before/after hooks.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, each_duplicate_line, group_stmts,
    is_group, method_loc,
};
use crate::cop::shared::call_method_name;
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

fn hook_lines<'a>(source: &SourceFile, hooks: &[Node<'a>]) -> Vec<(Node<'a>, usize)> {
    hooks
        .iter()
        .map(|h| (*h, source.offset_to_line_col(h.start_byte()).0))
        .collect()
}

fn report_hook_dupes(
    source: &SourceFile,
    cop: &ScatteredSetup,
    hook: &[u8],
    hooks: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let name = std::str::from_utf8(hook).unwrap_or("before");
    each_duplicate_line(&hook_lines(source, hooks), |h, _, others| {
        let (line, col) = method_loc(source, h);
        diagnostics.push(cop.diagnostic(
            source,
            line,
            col,
            format!(
                "Do not define multiple `{name}` hooks in the same example group (also defined on line {}).",
                others.join(", ")
            ),
        ));
    });
}

fn hooks_named<'a>(source: &SourceFile, stmts: &[Node<'a>], hook: &[u8]) -> Vec<Node<'a>> {
    stmts
        .iter()
        .copied()
        .filter(|s| hook_name(source, *s) == Some(hook))
        .collect()
}

fn check_body(
    source: &SourceFile,
    cop: &ScatteredSetup,
    body: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let stmts = group_stmts(body);
    for hook in [b"before" as &[u8], b"after"] {
        report_hook_dupes(source, cop, hook, &hooks_named(source, &stmts, hook), diagnostics);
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
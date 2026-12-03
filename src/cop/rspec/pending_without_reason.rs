//! RSpec/PendingWithoutReason — pending/skip need a reason.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, string_lit_text};
use crate::cop::shared::{argument_nodes, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct PendingWithoutReason;
const MSG: &str = "Give the reason for pending.";
const NAMES: &[&[u8]] = &[b"pending", b"skip", b"xit", b"xspecify", b"xexample"];

fn has_reason(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node).iter().any(|a| {
        string_lit_text(source, *a).is_some()
            || matches!(a.kind(), "simple_symbol" | "symbol" | "hash" | "pair")
    })
}

impl Cop for PendingWithoutReason {
    fn name(&self) -> &'static str { "RSpec/PendingWithoutReason" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else { return; };
        if !NAMES.contains(&method) { return; }
        if has_reason(source, node) { return; }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(PendingWithoutReason, "cops/rspec/pending_without_reason");
}

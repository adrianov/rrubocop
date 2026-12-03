//! RSpec/VariableDefinition — symbol names for let/subject.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, is_let_helper};
use crate::cop::shared::argument_nodes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VariableDefinition;
const MSG: &str = "Use symbols for variable names.";

impl Cop for VariableDefinition {
    fn name(&self) -> &'static str { "RSpec/VariableDefinition" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else { return; };
        if !is_let_helper(method) { return; }
        let style = config.get_str("EnforcedStyle", "symbols");
        let Some(first) = argument_nodes(node).into_iter().next() else { return; };
        let bad = if style == "symbols" {
            matches!(first.kind(), "string" | "raw_string")
        } else {
            matches!(first.kind(), "simple_symbol" | "symbol")
        };
        if !bad { return; }
        let (line, col) = source.offset_to_line_col(first.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VariableDefinition, "cops/rspec/variable_definition");
}

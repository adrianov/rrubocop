//! RSpec/UndescriptiveLiteralsDescription — ban bare number/bool descriptions.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, is_example, is_example_group};
use crate::cop::shared::argument_nodes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UndescriptiveLiteralsDescription;
const MSG: &str = "Description should be descriptive.";

fn undescriptive(node: Node<'_>) -> bool {
    matches!(node.kind(), "integer" | "float" | "true" | "false" | "nil")
}

impl Cop for UndescriptiveLiteralsDescription {
    fn name(&self) -> &'static str { "RSpec/UndescriptiveLiteralsDescription" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = bare_rspec_call(source, node) else { return; };
        if !(is_example(method) || is_example_group(method)) { return; }
        let Some(first) = argument_nodes(node).into_iter().next() else { return; };
        if !undescriptive(first) { return; }
        let (line, col) = source.offset_to_line_col(first.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UndescriptiveLiteralsDescription, "cops/rspec/undescriptive_literals_description");
}

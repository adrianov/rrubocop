//! Style/IfWithBooleanLiteralBranches — drop redundant bool `if`/`?:`.

mod cond;
mod detect;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct IfWithBooleanLiteralBranches;

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&SourceFile, Node<'_>, &CopConfig) -> bool =
    crate::cop::style::heuristics::matches_if_with_boolean_literal_branches;

impl Cop for IfWithBooleanLiteralBranches {
    fn name(&self) -> &'static str {
        "Style/IfWithBooleanLiteralBranches"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((at, msg)) = detect::offense(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(at);
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        IfWithBooleanLiteralBranches,
        "cops/style/if_with_boolean_literal_branches"
    );
}

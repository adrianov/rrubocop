use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DuplicateCaseCondition — repeated values in `case` `when` clauses.
pub struct DuplicateCaseCondition;

const MSG: &str = "Duplicate `when` condition detected.";

impl Cop for DuplicateCaseCondition {
    fn name(&self) -> &'static str {
        "Lint/DuplicateCaseCondition"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["case"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        let mut cur = node.walk();
        for clause in node.named_children(&mut cur).filter(|c| c.kind() == "when") {
            let mut wcur = clause.walk();
            for pattern in clause.named_children(&mut wcur).filter(|c| c.kind() == "pattern") {
                if seen.insert(node_bytes(source, pattern).to_vec()) {
                    continue;
                }
                report_pattern(self, source, pattern, diagnostics);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateCaseCondition, "cops/lint/duplicate_case_condition");
}

fn report_pattern(
    cop: &DuplicateCaseCondition,
    source: &SourceFile,
    pattern: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(pattern.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
}

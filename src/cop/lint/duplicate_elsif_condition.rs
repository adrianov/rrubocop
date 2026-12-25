use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DuplicateElsifCondition — repeated conditions in `if`/`elsif` chains.
pub struct DuplicateElsifCondition;

const MSG: &str = "Duplicate `elsif` condition detected.";

impl Cop for DuplicateElsifCondition {
    fn name(&self) -> &'static str {
        "Lint/DuplicateElsifCondition"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut previous: HashSet<Vec<u8>> = HashSet::new();
        let mut cur = Some(node);
        while let Some(n) = cur {
            match n.kind() {
                "if" | "elsif" => {
                    if let Some(condition) = n.child_by_field_name("condition") {
                        if !previous.insert(node_bytes(source, condition).to_vec()) {
                            let (line, col) = source.offset_to_line_col(condition.start_byte());
                            diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
                        }
                    }
                    cur = n.child_by_field_name("alternative");
                }
                // A nested `if` inside `else` is visited by the walker on
                // its own; RuboCop dedupes the overlapping offenses.
                _ => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateElsifCondition, "cops/lint/duplicate_elsif_condition");

}

//! Lint/NumberedParameterAssignment — assignment to `_1`-`_9` numbered params.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/numbered_parameter_assignment.rb

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/NumberedParameterAssignment.
pub struct NumberedParameterAssignment;

const NUM_PARAM_MSG: &str = "`_{n}` is reserved for numbered parameter; consider another name.";
const LVAR_MSG: &str = "`_{n}` is similar to numbered parameter; consider another name.";

fn numbered_number(name: &[u8]) -> Option<u32> {
    if name.len() < 2 || name[0] != b'_' {
        return None;
    }
    let digits = std::str::from_utf8(&name[1..]).ok()?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn message(name: &[u8]) -> Option<String> {
    let number = numbered_number(name)?;
    let template = if (1..=9).contains(&number) {
        NUM_PARAM_MSG
    } else {
        LVAR_MSG
    };
    Some(template.replace("{n}", &number.to_string()))
}

fn report(
    cop: &NumberedParameterAssignment,
    source: &SourceFile,
    anchor: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(message) = message(node_bytes(source, anchor)) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(anchor.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, message));
}

impl Cop for NumberedParameterAssignment {
    fn name(&self) -> &'static str {
        "Lint/NumberedParameterAssignment"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "operator_assignment", "left_assignment_list"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        match node.kind() {
            "assignment" | "operator_assignment" => {
                let Some(left) = node.child_by_field_name("left") else {
                    return;
                };
                if left.kind() != "identifier" {
                    return;
                }
                report(self, source, left, diagnostics);
            }
            "left_assignment_list" => {
                let mut cur = node.walk();
                for child in node.named_children(&mut cur).filter(|c| c.kind() == "identifier") {
                    report(self, source, child, diagnostics);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        NumberedParameterAssignment,
        "cops/lint/numbered_parameter_assignment"
    );
}

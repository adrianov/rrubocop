//! Style/OrAssignment — `x = x ? x : y` and `unless x; x = y; end` → `x ||= y`.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod patterns;

use patterns::{ternary_assignment, unless_assignment};

pub struct OrAssignment;

const MSG: &str = "Use the double pipe equals operator `||=` instead.";

fn or_assignment_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    match node.kind() {
        "assignment" => ternary_assignment(source, node),
        _ => unless_assignment(source, node),
    }
}

fn or_assignment_replacement(source: &SourceFile, left: Node<'_>, default: Node<'_>) -> String {
    let name = String::from_utf8_lossy(&source.as_bytes()[left.start_byte()..left.end_byte()])
        .into_owned();
    let default =
        String::from_utf8_lossy(&source.as_bytes()[default.start_byte()..default.end_byte()])
            .into_owned();
    format!("{name} ||= {default}")
}

impl Cop for OrAssignment {
    fn name(&self) -> &'static str {
        "Style/OrAssignment"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment", "unless", "unless_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((left, default)) = or_assignment_parts(source, node) else {
            return;
        };
        let msg = MSG.to_string();
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement: or_assignment_replacement(source, left, default),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OrAssignment, "cops/style/or_assignment");
}

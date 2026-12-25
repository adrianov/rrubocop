//! Style/TrailingUnderscoreVariable — no trailing `_`s in parallel assignment.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod ranges;

use ranges::unneeded_ranges;

pub struct TrailingUnderscoreVariable;

const MSG_PREFIX: &str = "Do not use trailing `_`s in parallel assignment. Prefer ";

fn rhs_start(assignment: Node<'_>) -> usize {
    assignment
        .child_by_field_name("right")
        .map(|r| r.start_byte())
        .unwrap_or(assignment.end_byte())
}

fn assignment_shape<'a>(_source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    (left.kind() == "left_assignment_list").then_some((node, left))
}

fn good_source(source: &SourceFile, node: Node<'_>, range: std::ops::Range<usize>) -> String {
    let mut good = String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()])
        .into_owned();
    let offset = range.start - node.start_byte();
    let len = range.end - range.start;
    if offset <= good.len() && offset + len <= good.len() {
        good.replace_range(offset..offset + len, "");
    }
    good
}

fn underscore_report(
    cop: &TrailingUnderscoreVariable,
    source: &SourceFile,
    node: Node<'_>,
    range: std::ops::Range<usize>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = format!(
        "{MSG_PREFIX}`{}`.",
        good_source(source, node, range.clone())
    );
    let (line, col) = source.offset_to_line_col(range.start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = range.end - range.start;
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: range.start,
            end: range.end,
            replacement: String::new(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for TrailingUnderscoreVariable {
    fn name(&self) -> &'static str {
        "Style/TrailingUnderscoreVariable"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((assignment, left)) = assignment_shape(source, node) else {
            return;
        };
        let allow_named = config.get_bool("AllowNamedUnderscoreVariables", true);
        for range in unneeded_ranges(source, assignment, left, allow_named) {
            underscore_report(self, source, node, range, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        TrailingUnderscoreVariable,
        "cops/style/trailing_underscore_variable"
    );
}

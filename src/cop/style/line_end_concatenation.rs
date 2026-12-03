//! Style/LineEndConcatenation — prefer `\` over `+`/`<<` at EOL.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&crate::parse::source::SourceFile, tree_sitter::Node<'_>, &crate::cop::CopConfig) -> bool =
    crate::cop::style::heuristics::matches_line_end_concatenation;

pub struct LineEndConcatenation;

impl Cop for LineEndConcatenation {
    fn name(&self) -> &'static str {
        "Style/LineEndConcatenation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(op) = concat_op(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(op.start_byte());
        let op_txt = std::str::from_utf8(node_bytes(source, op)).unwrap_or("+");
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Use `\\` instead of `{op_txt}` to concatenate multiline strings."),
        );
        if push_replace(
            &mut corrections,
            op.start_byte(),
            op.end_byte(),
            "\\",
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn concat_op<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    let op = binary_op(node)?;
    if !is_concat_op(source, op) || !quoted_string(left) || !quoted_string(right) {
        return None;
    }
    if op.end_position().row >= right.start_position().row {
        return None;
    }
    Some(op)
}

fn binary_op(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && matches!(c.kind(), "+" | "<<"))
}

fn is_concat_op(source: &SourceFile, op: Node<'_>) -> bool {
    matches!(node_bytes(source, op), b"+" | b"<<")
}

fn quoted_string(node: Node<'_>) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let mut cur = node.walk();
    let Some(open) = node.children(&mut cur).next() else {
        return false;
    };
    matches!(open.kind(), "\"" | "'")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(LineEndConcatenation, "cops/style/line_end_concatenation");
}

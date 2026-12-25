//! Style/TrailingMethodEndStatement — `end` of a multi-line method on its own line.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TrailingMethodEndStatement;

const MSG: &str = "Place the end statement of a multi-line method on its own line.";

fn line_of(source: &SourceFile, offset: usize) -> usize {
    source.offset_to_line_col(offset).0
}

fn col_of(source: &SourceFile, offset: usize) -> usize {
    source.offset_to_line_col(offset).1
}

fn end_token<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| !c.is_named() && node_bytes(source, *c) == b"end")
        .last()
}

/// `trailing_end?` — body present, method spans lines, and the body ends on
/// the `end` keyword's line.
fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let body = node.child_by_field_name("body")?;
    let end = end_token(source, node)?;
    let keyword_line = line_of(source, node.start_byte());
    let end_line = line_of(source, end.start_byte());
    if keyword_line == end_line {
        return None;
    }
    let body_end_line = line_of(source, body.end_byte().saturating_sub(1));
    (body_end_line == end_line).then_some(end)
}

fn push_end_newline(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    end: Node<'_>,
    cop_name: &'static str,
) {
    let indent = " ".repeat(col_of(source, node.start_byte()));
    corr.push(Correction {
        start: end.start_byte(),
        end: end.start_byte(),
        replacement: format!("\n{indent}"),
        cop_name,
        cop_index: 0,
    });
}

impl Cop for TrailingMethodEndStatement {
    fn name(&self) -> &'static str {
        "Style/TrailingMethodEndStatement"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // Reference registers `on_def` only — singleton defs are ignored.
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(end) = offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(end.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = end.end_byte() - end.start_byte();
        if let Some(corr) = corrections.as_deref_mut() {
            push_end_newline(corr, source, node, end, self.name());
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        TrailingMethodEndStatement,
        "cops/style/trailing_method_end_statement"
    );
}

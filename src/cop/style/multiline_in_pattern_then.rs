//! Style/MultilineInPatternThen — no `then` on multi-line `in` clauses.

use tree_sitter::Node;

use crate::cop::shared::{named_kids, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultilineInPatternThen;

const MSG: &str = "Do not use `then` for multiline `in` statement.";

struct InClause<'a> {
    then_keyword: Node<'a>,
    body: Option<Node<'a>>,
}

/// Parse the `in` clause: pattern, optional `then` keyword, optional body.
fn clause<'a>(node: Node<'a>) -> Option<InClause<'a>> {
    if node.kind() != "in_clause" {
        return None;
    }
    let then_node = named_kids(node).into_iter().find(|c| c.kind() == "then")?;
    Some(InClause {
        then_keyword: then_keyword(then_node)?,
        body: clause_body(then_node),
    })
}

/// The `then` node wraps the keyword token and the body statements.
fn then_keyword<'a>(then_node: Node<'a>) -> Option<Node<'a>> {
    then_node
        .children(&mut then_node.walk())
        .find(|c| !c.is_named() && c.kind() == "then")
}

fn clause_body(then_node: Node<'_>) -> Option<Node<'_>> {
    named_kids(then_node).into_iter().find(|c| c.kind() != "comment")
}

fn offense<'a>(source: &SourceFile, node: Node<'a>) -> Option<(usize, usize)> {
    let _ = source;
    let c = clause(node)?;
    // `then` is required only when the body starts on the clause's first line.
    if let Some(body) = c.body {
        if body.start_position().row == node.start_position().row {
            return None;
        }
    }
    Some((c.then_keyword.start_byte(), c.then_keyword.end_byte()))
}

impl Cop for MultilineInPatternThen {
    fn name(&self) -> &'static str {
        "Style/MultilineInPatternThen"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["in_clause"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end)) = offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = String::from_utf8_lossy(&source.as_bytes()[start..end])
            .chars()
            .count();
        diag.correctable = true;
        // Remove the `then` keyword plus preceding horizontal space.
        let s = whitespace_start(source.as_bytes(), start);
        push_replace(&mut corrections, s, end, String::new(), self.name());
        diag.corrected = true;
        diagnostics.push(diag);
    }
}

/// Back up over horizontal whitespace preceding the `then` keyword.
fn whitespace_start(bytes: &[u8], mut s: usize) -> usize {
    while s > 0 && (bytes[s - 1] == b' ' || bytes[s - 1] == b'\t') {
        s -= 1;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultilineInPatternThen, "cops/style/multiline_in_pattern_then");
}

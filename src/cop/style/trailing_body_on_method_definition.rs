//! Style/TrailingBodyOnMethodDefinition — body on its own line below the definition.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TrailingBodyOnMethodDefinition;

fn line_of(source: &SourceFile, offset: usize) -> usize {
    source.offset_to_line_col(offset).0
}

fn col_of(source: &SourceFile, offset: usize) -> usize {
    source.offset_to_line_col(offset).1
}

fn body_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("body")
}

/// `first_part_of(node.body)` — first statement of a multi-statement body.
fn first_body_part<'a>(body: Node<'a>) -> Node<'a> {
    let mut cur = body.walk();
    let stmts: Vec<Node<'_>> = body.children(&mut cur).filter(|c| c.is_named()).collect();
    if stmts.len() > 1 { stmts[0] } else { body }
}

/// Endless definitions (`def f = body`) have no closing `end` token.
fn endless(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "method" | "singleton_method") {
        return false;
    }
    let mut cur = node.walk();
    !node
        .children(&mut cur)
        .any(|c| !c.is_named() && node_bytes(source, c) == b"end")
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let body = body_statement(node)?;
    // Endless definitions (`def f = body`) are always accepted, even when the
    // body spans several lines.
    if endless(source, node) {
        return None;
    }
    let keyword_line = line_of(source, node.start_byte());
    let end_line = line_of(source, node.end_byte().saturating_sub(1));
    if keyword_line == end_line {
        // Single-line definitions are not handled here.
        return None;
    }
    if line_of(source, body.start_byte()) != keyword_line {
        return None;
    }
    Some((node, first_body_part(body)))
}

fn eol_comment<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let keyword_line = line_of(source, node.start_byte());
    let comments = crate::cop::shared::collect_comments(node);
    comments
        .into_iter()
        .find(|c| line_of(source, c.start_byte()) == keyword_line)
}

fn delete_token(corr: &mut Vec<Correction>, node: Node<'_>, cop_name: &'static str) {
    corr.push(Correction {
        start: node.start_byte(),
        end: node.end_byte(),
        replacement: String::new(),
        cop_name,
        cop_index: 0,
    });
}

fn insert_above(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    method: Node<'_>,
    text: &str,
    cop_name: &'static str,
) {
    let keyword_indent = " ".repeat(col_of(source, method.start_byte()));
    corr.push(Correction {
        start: method.start_byte(),
        end: method.start_byte(),
        replacement: format!("{text}\n{keyword_indent}"),
        cop_name,
        cop_index: 0,
    });
}

/// Move an end-of-line comment above the definition.
fn move_eol_comment_above(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    method: Node<'_>,
    cop_name: &'static str,
) {
    if let Some(comment) = eol_comment(source, method) {
        let text =
            String::from_utf8_lossy(&source.as_bytes()[comment.start_byte()..comment.end_byte()])
                .into_owned();
        delete_token(corr, comment, cop_name);
        insert_above(corr, source, method, &text, cop_name);
    }
}

fn push_body_break_corrections(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    method: Node<'_>,
    first_part: Node<'_>,
    indent_width: usize,
    cop_name: &'static str,
) {
    let indent = " ".repeat(col_of(source, method.start_byte()) + indent_width);
    // Break the line before the first body statement.
    corr.push(Correction {
        start: first_part.start_byte(),
        end: first_part.start_byte(),
        replacement: format!("\n{indent}"),
        cop_name,
        cop_index: 0,
    });
    move_eol_comment_above(corr, source, method, cop_name);
    // Remove the semicolon separating the keyword from the body.
    if let Some(semi) = anonymous_semicolon(source, method) {
        corr.push(Correction {
            start: semi.start_byte(),
            end: semi.end_byte(),
            replacement: String::new(),
            cop_name,
            cop_index: 0,
        });
    }
}

impl Cop for TrailingBodyOnMethodDefinition {
    fn name(&self) -> &'static str {
        "Style/TrailingBodyOnMethodDefinition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, first_part)) = offense(source, node) else {
            return;
        };
        const MSG: &str =
            "Place the first line of a multi-line method definition's body on its own line.";
        let (line, col) = source.offset_to_line_col(first_part.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = first_part.end_byte() - first_part.start_byte();
        if let Some(corr) = corrections.as_deref_mut() {
            let width = config.get_usize("IndentationWidth", 2);
            push_body_break_corrections(corr, source, method, first_part, width, self.name());
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

/// First anonymous `;` token of the method definition.
fn anonymous_semicolon<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && node_bytes(source, *c) == b";")
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        TrailingBodyOnMethodDefinition,
        "cops/style/trailing_body_on_method_definition"
    );
}

//! Style/RedundantHeredocDelimiterQuotes — drop quotes around heredoc tags.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantHeredocDelimiterQuotes;

impl Cop for RedundantHeredocDelimiterQuotes {
    fn name(&self) -> &'static str {
        "Style/RedundantHeredocDelimiterQuotes"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["heredoc_beginning"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(replacement) = redundant_replacement(source, node) else {
            return;
        };
        let msg = format!(
            "Remove the redundant heredoc delimiter quotes, use `{replacement}` instead."
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = node.end_byte() - node.start_byte();
        diag.corrected = push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
            self.name(),
        );
        diagnostics.push(diag);
    }
}

fn redundant_replacement(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let (heredoc_type, delimiter) = parse_opening(node_bytes(source, node))?;
    if !quoted_delim(&delimiter) {
        return None;
    }
    let body = heredoc_body(node)?;
    if end_needs_quotes(source, body) || single_quote_required(source, body, &delimiter) {
        return None;
    }
    Some(format!(
        "{heredoc_type}{}",
        delimiter.trim_matches(|c| c == '\'' || c == '"')
    ))
}

fn quoted_delim(delimiter: &str) -> bool {
    delimiter.starts_with('\'') || delimiter.starts_with('"')
}

fn single_quote_required(source: &SourceFile, body: Node<'_>, delimiter: &str) -> bool {
    delimiter.starts_with('\'') && needs_single_quotes(&heredoc_content(source, body))
}

fn parse_opening(bytes: &[u8]) -> Option<(String, String)> {
    let src = std::str::from_utf8(bytes).ok()?;
    let rest = src.strip_prefix("<<")?;
    let (ty, delim) = if let Some(r) = rest.strip_prefix('~') {
        ("<<~", r)
    } else if let Some(r) = rest.strip_prefix('-') {
        ("<<-", r)
    } else {
        ("<<", rest)
    };
    (!delim.is_empty()).then(|| (ty.to_string(), delim.to_string()))
}

fn end_needs_quotes(source: &SourceFile, body: Node<'_>) -> bool {
    body.named_children(&mut body.walk())
        .find(|c| c.kind() == "heredoc_end")
        .is_some_and(|end| {
            String::from_utf8_lossy(node_bytes(source, end))
                .trim()
                .chars()
                .any(|c| !c.is_ascii_alphanumeric() && c != '_')
        })
}

fn heredoc_body<'a>(beginning: Node<'a>) -> Option<Node<'a>> {
    let mut parent = beginning.parent()?;
    while parent.kind() != "program" {
        if let Some(next) = parent.next_sibling() {
            if next.kind() == "heredoc_body" {
                return Some(next);
            }
        }
        parent = parent.parent()?;
    }
    body_after_stmt(parent, beginning)
}

fn body_after_stmt<'a>(program: Node<'a>, beginning: Node<'a>) -> Option<Node<'a>> {
    let kids: Vec<_> = program.named_children(&mut program.walk()).collect();
    let idx = kids.iter().position(|k| contains_id(*k, beginning.id()))?;
    kids.get(idx + 1)
        .copied()
        .filter(|n| n.kind() == "heredoc_body")
}

fn contains_id(node: Node<'_>, id: usize) -> bool {
    node.id() == id || node.children(&mut node.walk()).any(|c| contains_id(c, id))
}

fn heredoc_content(source: &SourceFile, body: Node<'_>) -> String {
    body.named_children(&mut body.walk())
        .filter(|c| c.kind() == "heredoc_content")
        .map(|c| String::from_utf8_lossy(node_bytes(source, c)).into_owned())
        .collect()
}

fn needs_single_quotes(body: &str) -> bool {
    body.contains("#{") || body.contains("#@") || body.contains("#$") || body.contains('\\')
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantHeredocDelimiterQuotes,
        "cops/style/redundant_heredoc_delimiter_quotes"
    );
}

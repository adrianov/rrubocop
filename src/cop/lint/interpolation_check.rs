//! Lint/InterpolationCheck — interpolation in a single quoted string.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/interpolation_check.rb

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::{self, source::SourceFile};

/// Lint/InterpolationCheck.
pub struct InterpolationCheck;

const MSG: &str = "Interpolation in single quoted string detected. \
                   Use double quoted strings if you need interpolation.";

fn has_heredoc_child(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| c.kind().starts_with("heredoc"))
}

fn has_interpolation_child(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation")
}

/// Unescaped `#{ … }` present in the node text (lookbehind on `\`).
fn has_unescaped_interpolation(source: &SourceFile, node: Node<'_>) -> bool {
    let bytes = source.as_bytes();
    let (start, end) = (node.start_byte(), node.end_byte());
    let mut i = start;
    while i + 1 < end {
        if bytes[i] == b'#' && bytes[i + 1] == b'{' && (i == 0 || bytes[i - 1] != b'\\') {
            if bytes[i + 2..end].contains(&b'}') {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// Quote tokens: first and last anonymous children of the string node.
fn quote_tokens(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let mut cur = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cur).collect();
    let first = *children.first()?;
    let last = *children.last()?;
    (!first.is_named() && !last.is_named()).then_some((first, last))
}

/// Converting the outer single quotes to double quotes must stay valid syntax.
fn double_quoting_stays_valid(source: &SourceFile, node: Node<'_>) -> bool {
    let text = String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()])
        .into_owned();
    let converted = if text.starts_with('\'') && text.ends_with('\'') && text.len() >= 2 {
        format!("\"{}\"", &text[1..text.len() - 1])
    } else {
        text
    };
    let probe = SourceFile::from_bytes("probe.rb", converted.into_bytes());
    match parse::parse_ruby(&probe) {
        Ok(tree) => !tree.root_node().has_error(),
        Err(_) => false,
    }
}

fn quote_replacement(node_source: &str) -> (&'static str, &'static str) {
    if node_source.contains('"') {
        ("%{", "}")
    } else {
        ("\"", "\"")
    }
}

fn report(
    cop: &InterpolationCheck,
    source: &SourceFile,
    node: Node<'_>,
    begin: Node<'_>,
    end: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    let node_text =
        String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned();
    let (start_token, end_token) = quote_replacement(&node_text);
    diag.corrected |= swap_quotes(
        cop,
        &mut corrections,
        begin,
        end,
        start_token,
        end_token,
    );
    diagnostics.push(diag);
}

/// Replace both quote tokens; `true` when the whole rewrite applied.
fn swap_quotes(
    cop: &InterpolationCheck,
    corrections: &mut Option<&mut Vec<Correction>>,
    begin: Node<'_>,
    end: Node<'_>,
    start_token: &str,
    end_token: &str,
) -> bool {
    push_replace(corrections, begin.start_byte(), begin.end_byte(), start_token, cop.name())
        && push_replace(corrections, end.start_byte(), end.end_byte(), end_token, cop.name())
}

impl Cop for InterpolationCheck {
    fn name(&self) -> &'static str {
        "Lint/InterpolationCheck"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false // SafeAutoCorrect: false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["string"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if node.parent().is_some_and(|p| p.kind() == "regex") {
            return;
        }
        if has_interpolation_child(node) || has_heredoc_child(node) {
            return;
        }
        if !has_unescaped_interpolation(source, node) {
            return;
        }
        let Some((begin, end)) = quote_tokens(node) else {
            return;
        };
        if !double_quoting_stays_valid(source, node) {
            return;
        }
        report(self, source, node, begin, end, diagnostics, corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(InterpolationCheck, "cops/lint/interpolation_check");
}

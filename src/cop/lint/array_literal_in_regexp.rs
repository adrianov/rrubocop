use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/ArrayLiteralInRegexp — array literal interpolated inside a regexp.
pub struct ArrayLiteralInRegexp;

const MSG_CHARACTER_CLASS: &str =
    "Use a character class instead of interpolating an array in a regexp.";
const MSG_ALTERNATION: &str =
    "Use alternation instead of interpolating an array in a regexp.";
const MSG_UNKNOWN: &str =
    "Use alternation or a character class instead of interpolating an array in a regexp.";

const LITERAL_KINDS: &[&str] = &[
    "string",
    "bare_string",
    "simple_symbol",
    "symbol",
    "delimited_symbol",
    "bare_symbol",
    "integer",
    "float",
    "character",
    "true",
    "false",
    "nil",
];

fn regexp_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '.' | '*' | '+' | '?' | '^' | '$' | '(' | ')' | '[' | ']' | '{' | '}' | '|'
            | '\\' | '-' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn has_interpolation(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation" || has_interpolation(c))
}

/// Element value as RuboCop sees it (`value.value` or source fallback).
fn element_value(source: &SourceFile, node: Node<'_>) -> String {
    match node.kind() {
        "simple_symbol" | "bare_symbol" => {
            let bytes = node_bytes(source, node);
            String::from_utf8_lossy(bytes.strip_prefix(b":").unwrap_or(bytes)).into_owned()
        }
        "delimited_symbol" | "symbol" | "string" | "bare_string" => inner_content(source, node),
        k if k.starts_with("true") || k == "false" || k == "nil" => k.to_string(),
        "character" => node_text(source, node).trim_start_matches('?').to_string(),
        _ => node_text(source, node),
    }
}

fn inner_content(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
        .collect()
}

fn array_elements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() != "," && c.kind() != "comment")
        .collect()
}

/// Last expression of a regexp interpolation when it is an array literal.
fn regexp_array_expr(node: Node<'_>) -> Option<Node<'_>> {
    if node.parent().map(|p| p.kind()) != Some("regex") {
        return None;
    }
    let mut cur = node.walk();
    let expr = node.named_children(&mut cur).last()?;
    matches!(expr.kind(), "array" | "string_array" | "symbol_array").then_some(expr)
}

impl Cop for ArrayLiteralInRegexp {
    fn name(&self) -> &'static str {
        "Lint/ArrayLiteralInRegexp"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["interpolation"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(expr) = regexp_array_expr(node) else {
            return;
        };
        if let Some((prefix, replacement)) = offense_parts(source, expr) {
            emit(self, source, node, prefix, &replacement, diagnostics, corrections);
        } else {
            let (line, col) = source.offset_to_line_col(node.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG_UNKNOWN.to_string()));
        }
    }
}

/// `(message-constant, replacement)` for a literal array; `None` for
/// nonliteral values (reported without a correction).
fn offense_parts(source: &SourceFile, expr: Node<'_>) -> Option<(&'static str, String)> {
    let values = literal_values(source, expr)?;
    let parts = escaped(&values);
    if values.iter().all(|v| v.chars().count() == 1) {
        Some((MSG_CHARACTER_CLASS, format!("[{}]", parts.join(""))))
    } else {
        Some((MSG_ALTERNATION, format!("(?:{})", parts.join("|"))))
    }
}

/// Element values, or `None` when any element is nonliteral.
fn literal_values(source: &SourceFile, expr: Node<'_>) -> Option<Vec<String>> {
    let elements = array_elements(expr);
    if !elements
        .iter()
        .all(|e| LITERAL_KINDS.contains(&e.kind()) && !has_interpolation(*e))
    {
        return None;
    }
    Some(elements.iter().map(|e| element_value(source, *e)).collect())
}

fn emit(
    cop: &ArrayLiteralInRegexp,
    source: &SourceFile,
    node: Node<'_>,
    message: &str,
    replacement: &str,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message.to_string());
    if let Some(corr) = corrections.as_mut() {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.end_byte(),
            replacement: replacement.to_string(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn escaped(values: &[String]) -> Vec<String> {
    values.iter().map(|v| regexp_escape(v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ArrayLiteralInRegexp, "cops/lint/array_literal_in_regexp");
}

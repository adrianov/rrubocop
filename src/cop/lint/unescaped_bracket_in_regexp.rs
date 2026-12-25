//! Lint/UnescapedBracketInRegexp — unescaped `]` in regexp literals and
//! `Regexp.new`/`Regexp.compile` strings.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/unescaped_bracket_in_regexp.rb
//!
//! The reference scans regexp_parser's LITERAL expressions with
//! `/(?<!\\)\]/` and skips a `]` at position 0 of a run (Ruby itself does not
//! warn there). Literal runs restart after every non-literal token (escape,
//! class, group, anchor, alternation, quantifier, interpolation), which the
//! scanner in [`scan`] reproduces with a `prev_literal` flag.

use tree_sitter::Node;

use crate::cop::shared::{call_receiver, is_const_named, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod scan;

use scan::scan_body;

/// Lint/UnescapedBracketInRegexp.
pub struct UnescapedBracketInRegexp;

const MSG: &str = "Regular expression has `]` without escape.";

/// `]` offense sites within a regexp literal body. One scanner runs over the
/// whole body so class/run state carries across string_content pieces;
/// interpolation ranges are opaque and break the literal run.
fn regexp_hits(source: &SourceFile, node: Node<'_>) -> Vec<usize> {
    let Some((kids, body_start, body_end)) = regexp_body_span(node) else {
        return Vec::new();
    };
    let interps = interpolation_ranges(&kids, body_start);
    let bytes = &source.as_bytes()[body_start..body_end];
    scan_body(bytes, body_start, &interps)
}

/// (`children`, body start, body end) between the regexp open and closer.
fn regexp_body_span<'a>(node: Node<'a>) -> Option<(Vec<Node<'a>>, usize, usize)> {
    let mut cur = node.walk();
    let kids: Vec<Node<'a>> = node.children(&mut cur).collect();
    let open = kids.first().copied()?;
    let body_start = open.end_byte();
    let body_end = kids.last().map(|k| k.start_byte()).unwrap_or(body_start);
    (body_end > body_start).then_some((kids, body_start, body_end))
}

/// Interpolation spans (relative to the body start) inside the regexp body.
fn interpolation_ranges(kids: &[Node<'_>], body_start: usize) -> Vec<(usize, usize)> {
    kids.iter()
        .filter(|c| c.kind() == "interpolation")
        .map(|c| (c.start_byte() - body_start, c.end_byte() - body_start))
        .collect()
}

/// `]` offense sites within a `Regexp.new`/`compile` string literal.
fn constructor_hits(source: &SourceFile, node: Node<'_>) -> Vec<usize> {
    let Some(recv) = call_receiver(node) else {
        return Vec::new();
    };
    if !is_const_named(source, recv, b"Regexp") {
        return Vec::new();
    }
    let Some(first) = args_of(node).into_iter().next() else {
        return Vec::new();
    };
    if first.kind() != "string" || has_interpolation(first) {
        return Vec::new();
    }
    let content = string_content_bytes(source, first);
    scan_body(&content, string_content_start(first), &[])
}

fn args_of(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(list) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut cur = list.walk();
    list.named_children(&mut cur).collect()
}

fn has_interpolation(node: Node<'_>) -> bool {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if n.kind() == "interpolation" {
            return true;
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    false
}

fn string_content_bytes(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .flat_map(|c| node_bytes(source, c).to_vec())
        .collect()
}

/// Byte offset of the string content inside its literal.
fn string_content_start(node: Node<'_>) -> usize {
    node.children(&mut node.walk())
        .find(|c| c.kind() == "string_content")
        .map(|c| c.start_byte())
        .unwrap_or(0)
}

impl Cop for UnescapedBracketInRegexp {
    fn name(&self) -> &'static str {
        "Lint/UnescapedBracketInRegexp"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false // Enabled: pending
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["regex", "call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new", b"compile"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let hits = if node.kind() == "regex" {
            regexp_hits(source, node)
        } else {
            constructor_hits(source, node)
        };
        for byte in hits {
            let (line, col) = source.offset_to_line_col(byte);
            let mut diag = self.diagnostic(source, line, col, MSG.to_string());
            if let Some(corr) = corrections.as_deref_mut() {
                corr.push(Correction {
                    start: byte,
                    end: byte + 1,
                    replacement: "\\]".to_string(),
                    cop_name: self.name(),
                    cop_index: 0,
                });
                diag.corrected = true;
            }
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        UnescapedBracketInRegexp,
        "cops/lint/unescaped_bracket_in_regexp"
    );
}

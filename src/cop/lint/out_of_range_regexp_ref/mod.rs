//! Lint/OutOfRangeRegexpRef — `$N` beyond the regexp capture count.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/out_of_range_regexp_ref.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

mod walk;

use walk::{State, walk};

/// Lint/OutOfRangeRegexpRef.
pub struct OutOfRangeRegexpRef;

/// Regexp conditions of a `when` clause, document order.
fn when_regexp_conditions(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        match child.kind() {
            "regex" => out.push(child),
            "pattern" => {
                let mut pc = child.walk();
                for inner in child.named_children(&mut pc) {
                    if inner.kind() == "regex" {
                        out.push(inner);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Regexp patterns of an `in_clause`: all regexp descendants of the named
/// children before the `then` body.
fn in_pattern_regexps(node: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
    for child in kids {
        if child.is_named() && child.kind() != "then" {
            collect_regex_descendants(child, &mut out);
        }
    }
    out
}

fn collect_regex_descendants<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if node.kind() == "regex" {
        out.push(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_regex_descendants(child, out);
    }
}

impl Cop for OutOfRangeRegexpRef {
    fn name(&self) -> &'static str {
        "Lint/OutOfRangeRegexpRef"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        false
    }

    fn safe_autocorrect(&self) -> bool {
        false // Safe: false
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut state = State { valid_ref: Some(0) };
        let cop = OutOfRangeRegexpRef;
        walk(&cop, &mut state, source, tree.root_node(), diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(OutOfRangeRegexpRef, "cops/lint/out_of_range_regexp_ref");
}

/// Regexp body extraction and capture-group counting for
/// Lint/OutOfRangeRegexpRef.

fn interpolated(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation")
}

fn regexp_body(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if child.kind() == "interpolation" {
            continue;
        }
        out.extend_from_slice(&source.as_bytes()[child.start_byte()..child.end_byte()]);
    }
    out
}

/// `(named, numbered)` capturing group counts over regexp body bytes.
fn captures(bytes: &[u8]) -> (usize, usize) {
    let mut named = 0;
    let mut numbered = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'[' => i = skip_char_class(bytes, i + 1),
            b'(' if bytes.get(i + 1) == Some(&b'?') => {
                i = scan_question_group(bytes, i + 2, &mut named)
            }
            b'(' => {
                numbered += 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    (named, numbered)
}

fn skip_char_class(bytes: &[u8], mut i: usize) -> usize {
    if bytes.get(i) == Some(&b'^') {
        i += 1;
    }
    if bytes.get(i) == Some(&b']') {
        i += 1; // literal first `]`
    }
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b']' => return i + 1,
            _ => i += 1,
        }
    }
    i
}

fn scan_question_group(bytes: &[u8], mut i: usize, named: &mut usize) -> usize {
    match bytes.get(i) {
        Some(b'#') => {
            while i < bytes.len() {
                let b = bytes[i];
                i += 1;
                if b == b')' {
                    break;
                }
            }
            i
        }
        Some(b'<') | Some(b'\'') => {
            let lookbehind = matches!(bytes.get(i + 1), Some(b'=') | Some(b'!'));
            if !lookbehind {
                *named += 1;
            }
            i + 1
        }
        _ => i,
    }
}

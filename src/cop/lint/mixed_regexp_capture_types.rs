//! Lint/MixedRegexpCaptureTypes — no mixing of named and numbered captures.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/mixed_regexp_capture_types.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/MixedRegexpCaptureTypes.
pub struct MixedRegexpCaptureTypes;

const MSG: &str = "Do not mix named captures and numbered captures in a Regexp literal.";

/// Interpolation present in the regexp literal.
fn interpolated(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation")
}

/// Regexp body bytes with absolute offsets, interpolations removed.
fn body_bytes<'a>(source: &SourceFile, node: Node<'a>) -> Vec<(usize, u8)> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if child.kind() == "interpolation" {
            continue;
        }
        for pos in child.start_byte()..child.end_byte() {
            out.push((pos, source.as_bytes()[pos]));
        }
    }
    out
}

/// `(named, numbered)` capturing group counts over regexp body bytes.
fn count_captures(bytes: &[(usize, u8)]) -> (usize, usize) {
    let mut named = 0;
    let mut numbered = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i].1;
        if b == b'\\' {
            i += 2;
        } else if b == b'[' {
            i = skip_char_class(bytes, i + 1);
        } else if b == b'(' {
            i = open_group(bytes, i, &mut named, &mut numbered);
        } else {
            i += 1;
        }
    }
    (named, numbered)
}

/// Consume a `(` group: `(?…)` forms via their scanner, plain `(` counts.
fn open_group(bytes: &[(usize, u8)], i: usize, named: &mut usize, numbered: &mut usize) -> usize {
    if i + 1 < bytes.len() && bytes[i + 1].1 == b'?' {
        scan_question_group(bytes, i + 2, named)
    } else {
        *numbered += 1;
        i + 1
    }
}

/// After `(?`: named group detection; `(?#…)` comments are skipped wholly.
fn scan_question_group(bytes: &[(usize, u8)], mut i: usize, named: &mut usize) -> usize {
    match bytes.get(i).map(|&(_, b)| b) {
        Some(b'#') => {
            while i < bytes.len() {
                let b = bytes[i].1;
                i += 1;
                if b == b')' {
                    break;
                }
            }
            i
        }
        Some(b'<') | Some(b'\'') => {
            // Lookbehind `(?<=` / `(?<!` is not a capture.
            let is_lookbehind = matches!(
                bytes.get(i + 1).map(|&(_, b)| b),
                Some(b'=') | Some(b'!')
            );
            if !is_lookbehind {
                *named += 1;
            }
            i + 1
        }
        _ => i,
    }
}

/// Returns the index just past a `[...]` class (or `end` when unterminated).
fn skip_char_class(bytes: &[(usize, u8)], mut i: usize) -> usize {
    if bytes.get(i).map(|&(_, b)| b) == Some(b'^') {
        i += 1;
    }
    if bytes.get(i).map(|&(_, b)| b) == Some(b']') {
        i += 1; // literal first `]`
    }
    while i < bytes.len() {
        let b = bytes[i].1;
        if b == b'\\' {
            i += 2;
            continue;
        }
        if b == b']' {
            return i + 1;
        }
        i += 1;
    }
    i
}

impl Cop for MixedRegexpCaptureTypes {
    fn name(&self) -> &'static str {
        "Lint/MixedRegexpCaptureTypes"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["regex"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if interpolated(node) {
            return;
        }
        let (named, numbered) = count_captures(&body_bytes(source, node));
        if named == 0 || numbered == 0 {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MixedRegexpCaptureTypes, "cops/lint/mixed_regexp_capture_types");
}

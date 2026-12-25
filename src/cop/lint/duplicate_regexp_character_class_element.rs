//! Lint/DuplicateRegexpCharacterClassElement — duplicate elements inside `[...]`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/duplicate_regexp_character_class_element.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod scan;

use scan::{Body, is_octal, scan_class};

/// Lint/DuplicateRegexpCharacterClassElement.
pub struct DuplicateRegexpCharacterClassElement;

const MSG: &str = "Duplicate element inside regexp character class";

/// Flat regexp body bytes with absolute offsets, interpolations removed.
fn body_bytes(source: &SourceFile, node: Node<'_>) -> Vec<(usize, u8)> {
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

/// (pos, len) spans of duplicate elements inside every class, sorted.
fn class_duplicates(bytes: &[(usize, u8)]) -> Vec<(usize, usize)> {
    let mut dups = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].1 == b'[' {
            i = scan_class(bytes, i + 1, bytes.len(), &mut dups);
        } else {
            i += 1;
        }
    }
    dups.sort();
    dups
}

fn report_duplicates(
    cop: &DuplicateRegexpCharacterClassElement,
    source: &SourceFile,
    dups: &[(usize, usize)],
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (pos, len) in dups {
        let (line, col) = source.offset_to_line_col(*pos);
        let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: *pos,
                end: pos + len,
                replacement: String::new(),
                cop_name: cop.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

impl Cop for DuplicateRegexpCharacterClassElement {
    fn name(&self) -> &'static str {
        "Lint/DuplicateRegexpCharacterClassElement"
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
        &["regex"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let bytes = body_bytes(source, node);
        if bytes.is_empty() {
            return;
        }
        let dups = class_duplicates(&bytes);
        report_duplicates(self, source, &dups, corrections, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        DuplicateRegexpCharacterClassElement,
        "cops/lint/duplicate_regexp_character_class_element"
    );
}

/// Length of the escape sequence starting at `i` (backslash included).
pub(super) fn escape_len(bytes: &Body, i: usize, end: usize) -> usize {
    if i + 1 >= end {
        return 1;
    }
    match bytes[i + 1].1 {
        b'x' | b'u' => hex_escape_len(bytes, i, end),
        c if is_octal(c) => octal_escape_len(bytes, i),
        _ => 2,
    }
}

/// `\x{…}` / `\u{…}` braces, or `\xHH` (2 digits) / `\uHHHH` (4 digits).
fn hex_escape_len(bytes: &Body, i: usize, end: usize) -> usize {
    if bytes.get(i + 2).map(|p| p.1) == Some(b'{') {
        return brace_hex_len(bytes, i, i + 3, end);
    }
    let max_digits = if bytes[i + 1].1 == b'u' { 4 } else { 2 };
    2 + digit_run(bytes, i + 2, max_digits)
}

/// Span to the closing `}` of a `\x{…}`-style escape, `}` included.
fn brace_hex_len(bytes: &Body, start: usize, mut j: usize, end: usize) -> usize {
    while j < end && bytes[j].1 != b'}' {
        j += 1;
    }
    (j + 1).min(end) - start
}

/// Longest hex-digit run after `\x`/`\u`, capped by the escape's width.
fn digit_run(bytes: &Body, start: usize, max: usize) -> usize {
    let mut len = 0;
    while len < max
        && bytes
            .get(start + len)
            .map(|p| p.1)
            .is_some_and(|b| b.is_ascii_hexdigit())
    {
        len += 1;
    }
    len
}

/// `\NNN` octal continuation length (max 3 digits).
fn octal_escape_len(bytes: &Body, i: usize) -> usize {
    let mut len = 2;
    while len < 4 && bytes.get(i + len).map(|p| p.1).is_some_and(is_octal) {
        len += 1;
    }
    len
}

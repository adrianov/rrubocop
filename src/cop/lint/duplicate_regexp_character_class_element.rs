//! Lint/DuplicateRegexpCharacterClassElement — duplicate elements inside `[...]`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/duplicate_regexp_character_class_element.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod escape;
mod scan;

use scan::scan_class;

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

//! Lint/DuplicateRescueException — repeated exceptions in `rescue` clauses.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/duplicate_rescue_exception.rb

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DuplicateRescueException.
pub struct DuplicateRescueException;

const MSG: &str = "Duplicate `rescue` exception detected.";

/// Sibling `rescue` clauses belonging to the same rescue chain.
fn chain_of<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let Some(parent) = node.parent() else {
        return vec![node];
    };
    let mut cur = parent.walk();
    parent
        .named_children(&mut cur)
        .filter(|c| c.kind() == "rescue")
        .collect()
}

/// Exception nodes of a rescue clause (comma separators excluded).
fn exceptions(node: Node<'_>) -> Vec<Node<'_>> {
    let Some(exc) = node.child_by_field_name("exceptions") else {
        return Vec::new();
    };
    let mut cur = exc.walk();
    exc.named_children(&mut cur).filter(|c| c.kind() != ",").collect()
}

impl Cop for DuplicateRescueException {
    fn name(&self) -> &'static str {
        "Lint/DuplicateRescueException"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["rescue"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !node.is_named() {
            return;
        }
        // The whole chain is processed once, at its first clause.
        let chain = chain_of(node);
        if chain.first().map(|n| n.id()) != Some(node.id()) {
            return;
        }
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        for clause in chain {
            for exc in exceptions(clause) {
                if seen.insert(node_bytes(source, exc).to_vec()) {
                    continue;
                }
                report(self, source, exc, diagnostics, corrections.as_deref_mut());
            }
        }
    }
}

fn report(
    cop: &DuplicateRescueException,
    source: &SourceFile,
    exc: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(exc.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    if let Some(corr) = corrections.as_deref_mut() {
        // Remove `, Exc` — from the end of the previous element (or clause
        // start when first) through the duplicate.
        let start = removal_start(exc);
        corr.push(Correction {
            start,
            end: exc.end_byte(),
            replacement: String::new(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn removal_start(exc: Node<'_>) -> usize {
    exc.prev_sibling()
        .filter(|s| s.kind() == ",")
        .and_then(|s| s.prev_sibling())
        .map(|p| p.end_byte())
        .unwrap_or_else(|| exc.parent().map(|p| p.start_byte()).unwrap_or(exc.start_byte()))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DuplicateRescueException, "cops/lint/duplicate_rescue_exception");
}

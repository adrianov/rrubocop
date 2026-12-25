//! Lint/TripleQuotes — strings delimited by an odd number of quotes > 1.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/triple_quotes.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/TripleQuotes.
pub struct TripleQuotes;

const MSG: &str = "Delimiting a string with multiple quotes has no effect, use a single quote instead.";

fn leading_quote_run(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .take_while(|&&b| b == b'"' || b == b'\'')
        .count()
}

fn is_empty_string(node: Node<'_>) -> bool {
    node.kind() == "string" && node.named_child_count() == 0
}

impl Cop for TripleQuotes {
    fn name(&self) -> &'static str {
        "Lint/TripleQuotes"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["chained_string"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if leading_quote_run(node_bytes(source, node)) < 3 {
            return;
        }
        let Some(empty) = empty_children(node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if drop_empty_parts(corrections.as_deref_mut(), &empty, self.name()) {
            diag.corrected = true;
        }
        let _ = node_text(source, node);
        diagnostics.push(diag);
    }
}

/// Empty `str` parts to drop; keeps one when the node is all-empty.
fn empty_children(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    let mut cur = node.walk();
    let mut empty: Vec<Node<'_>> = node
        .named_children(&mut cur)
        .filter(|c| is_empty_string(*c))
        .collect();
    if empty.is_empty() {
        return None;
    }
    // If the node is composed of only empty `str` nodes, keep one.
    if empty.len() == node.named_child_count() {
        empty.remove(0);
    }
    Some(empty)
}

fn drop_empty_parts(
    mut corrections: Option<&mut Vec<Correction>>,
    parts: &[Node<'_>],
    cop: &'static str,
) -> bool {
    let Some(corr) = corrections.as_deref_mut() else {
        return false;
    };
    for part in parts {
        corr.push(Correction {
            start: part.start_byte(),
            end: part.end_byte(),
            replacement: String::new(),
            cop_name: cop,
            cop_index: 0,
        });
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TripleQuotes, "cops/lint/triple_quotes");
}

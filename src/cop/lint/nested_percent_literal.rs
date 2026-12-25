//! Lint/NestedPercentLiteral — percent literals nested inside percent literals.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/nested_percent_literal.rb

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/NestedPercentLiteral.
pub struct NestedPercentLiteral;

const MSG: &str = "Within percent literals, nested percent literals do not \
                   function and may be unwanted in the result.";

/// PreferredDelimiters::PERCENT_LITERAL_TYPES.
const PERCENT_LITERAL_TYPES: &[&str] = &[
    "%", "%i", "%I", "%q", "%Q", "%r", "%s", "%w", "%W", "%x",
];

const PERCENT_ARRAY_KINDS: &[&str] = &["string_array", "symbol_array", "%w", "%W", "%i", "%I"];

fn element_starts_with_percent_type(text: &str) -> bool {
    PERCENT_LITERAL_TYPES.iter().any(|t| {
        text.starts_with(t)
            && text[t.len()..]
                .starts_with(|c: char| !c.is_alphanumeric() && c != '_')
    })
}

fn contains_percent_literals(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|child| element_starts_with_percent_type(&node_text(source, child)))
}

impl Cop for NestedPercentLiteral {
    fn name(&self) -> &'static str {
        "Lint/NestedPercentLiteral"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        PERCENT_ARRAY_KINDS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !contains_percent_literals(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NestedPercentLiteral, "cops/lint/nested_percent_literal");
}

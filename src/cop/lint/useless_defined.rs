//! Lint/UselessDefined — `defined?` with a string/symbol argument is always truthy.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_defined.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct UselessDefined;

/// RuboCop TYPES: str/dstr → 'string', sym/dsym → 'symbol'.
/// `defined?(…)` operands are wrapped in `parenthesized_statements`;
/// `defined? :sym` / `defined? "str"` pass the literal directly.
fn argument_type(source: &SourceFile, operand: Node<'_>) -> Option<&'static str> {
    let mut cur = operand.walk();
    let inner = if operand.kind() == "parenthesized_statements" {
        operand.named_children(&mut cur).next()?
    } else {
        operand
    };
    match inner.kind() {
        "string" => Some("string"),
        "simple_symbol" | "symbol" | "delimited_symbol" => Some("symbol"),
        _ => {
            let _ = source;
            None
        }
    }
}

fn is_defined_operator(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "defined?")
}

fn operand_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("operand")
        .or_else(|| {
            let mut cur = node.walk();
            node.named_children(&mut cur).next()
        })
}

impl Cop for UselessDefined {
    fn name(&self) -> &'static str {
        "Lint/UselessDefined"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_defined_operator(node) {
            return;
        }
        let Some(operand) = operand_of(node) else {
            return;
        };
        let Some(ty) = argument_type(source, operand) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let message = format!(
            "Calling `defined?` with a {ty} argument will always return a truthy value."
        );
        let mut diag = self.diagnostic(source, line, col, message);
        diag.highlight_length = node.end_byte() - node.start_byte();
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UselessDefined, "cops/lint/useless_defined");
}

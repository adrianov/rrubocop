//! Lint/TopLevelReturnWithArgument — `return 1` at the top level is void.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/top_level_return_with_argument.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/TopLevelReturnWithArgument.
pub struct TopLevelReturnWithArgument;

const MSG: &str = "Top level return with argument detected.";

fn ancestors_of(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let mut next = node.parent();
    std::iter::from_fn(move || {
        let cur = next?;
        next = cur.parent();
        Some(cur)
    })
}

fn inside_callable(node: Node<'_>) -> bool {
    ancestors_of(node).any(|a| {
        matches!(
            a.kind(),
            "method" | "singleton_method" | "block" | "do_block" | "lambda"
        )
    })
}

fn has_arguments(node: Node<'_>) -> bool {
    node.children(&mut node.walk())
        .find(|c| c.kind() == "argument_list")
        .is_some_and(|args| args.named_child_count() > 0)
}

impl Cop for TopLevelReturnWithArgument {
    fn name(&self) -> &'static str {
        "Lint/TopLevelReturnWithArgument"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["return"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if inside_callable(node) || !has_arguments(node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement: "return".to_string(),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TopLevelReturnWithArgument, "cops/lint/top_level_return_with_argument");
}

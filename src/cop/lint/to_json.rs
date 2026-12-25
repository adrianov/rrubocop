//! Lint/ToJSON — `def to_json` must accept an optional argument.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/to_json.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/ToJSON.
pub struct ToJson;

const MSG: &str =
    "`#to_json` requires an optional argument to be parsable via JSON.generate(obj).";

fn zero_params(node: Node<'_>) -> bool {
    match node.child_by_field_name("parameters") {
        None => true,
        Some(params) => params.named_child_count() == 0,
    }
}

impl Cop for ToJson {
    fn name(&self) -> &'static str {
        "Lint/ToJSON"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        if node_bytes(source, name) != b"to_json" || !zero_params(node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if add_correction(corrections.as_deref_mut(), name, self.name()) {
            diag.corrected = true;
        }
        let _ = node_text(source, node);
        diagnostics.push(diag);
    }
}

fn add_correction(
    corrections: Option<&mut Vec<Correction>>,
    name: Node<'_>,
    cop: &'static str,
) -> bool {
    match corrections {
        Some(corr) => {
            corr.push(Correction {
                start: name.end_byte(),
                end: name.end_byte(),
                replacement: "(*_args)".to_string(),
                cop_name: cop,
                cop_index: 0,
            });
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ToJson, "cops/lint/to_json");
}

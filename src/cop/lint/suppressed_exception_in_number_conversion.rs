//! Lint/SuppressedExceptionInNumberConversion — `Integer(arg) rescue nil`
//! swallows unrelated exceptions; use `Integer(arg, exception: false)`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/suppressed_exception_in_number_conversion.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod detect;

use detect::{check_modifier, check_rescue};

/// Lint/SuppressedExceptionInNumberConversion.
pub struct SuppressedExceptionInNumberConversion;

const MSG: &str = "Use `%s` instead.";

fn push(
    cop: &SuppressedExceptionInNumberConversion,
    source: &SourceFile,
    start: usize,
    end: usize,
    prefer_text: String,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let message = MSG.replace("%s", &prefer_text);
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, message);
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start,
            end,
            replacement: prefer_text,
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for SuppressedExceptionInNumberConversion {
    fn name(&self) -> &'static str {
        "Lint/SuppressedExceptionInNumberConversion"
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
        &["rescue", "rescue_modifier"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if node.kind() == "rescue_modifier" {
            check_modifier(self, source, node, diagnostics, corrections);
        } else {
            check_rescue(self, source, node, diagnostics, corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        SuppressedExceptionInNumberConversion,
        "cops/lint/suppressed_exception_in_number_conversion"
    );
}

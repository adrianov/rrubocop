//! Rails/RedundantTravelBack — `travel_back` is called automatically at the end
//! of the test (Rails 5.2+).
//!
//! Reference: rubocop-rails 2.32.0 Rails/RedundantTravelBack.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantTravelBack;

const MSG: &str = "Redundant `travel_back` detected.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

/// Bare `travel_back` in a call position, not an assignment or block-pass.
fn is_plain_travel_back(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "identifier" {
        return true;
    }
    // Bare vcall, method name, or receiver position; RuboCop restricts on
    // `send` only, so skip assignments and block-pass positions.
    if node_bytes(source, node) != b"travel_back" {
        return false;
    }
    !matches!(
        node.parent().map(|p| p.kind()),
        Some("assignment") | Some("block_argument") | Some("left_assignment_list")
    )
}

fn inside_teardown_or_after(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(ancestor) = cur {
        match ancestor.kind() {
            "method" => {
                if let Some(name) = ancestor.child_by_field_name("name") {
                    if node_bytes(source, name) == b"teardown" {
                        return true;
                    }
                }
            }
            "block" | "do_block" => {
                if let Some(parent) = ancestor.parent().filter(|p| is_call_kind(p.kind())) {
                    if call_method_name(source, parent) == Some(b"after") {
                        return true;
                    }
                }
            }
            _ => {}
        }
        cur = ancestor.parent();
    }
    false
}

/// `range_by_whole_lines(node, include_final_newline: true)`.
fn whole_lines_range(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let (start_line, _) = source.offset_to_line_col(node.start_byte());
    let (end_line, _) = source.offset_to_line_col(node.end_byte());
    let start = source.line_start(start_line).unwrap_or(node.start_byte());
    let end = source
        .line_start(end_line + 1)
        .unwrap_or(source.as_bytes().len());
    (start, end)
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !is_plain_travel_back(source, node) {
        return;
    }
    if !inside_teardown_or_after(source, node) {
        return;
    }
    let (start, end) = whole_lines_range(source, node);
    let mut hit = Hit::new(node.start_byte(), node.end_byte(), MSG.to_string());
    hit.edits.push((start, end, String::new()));
    emit_opt(cop, source, Some(hit), diagnostics, corrections);
}

impl Cop for RedundantTravelBack {
    fn name(&self) -> &'static str {
        "Rails/RedundantTravelBack"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/spec/**/*.rb", "**/test/**/*.rb"]
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call", "identifier"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"travel_back"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantTravelBack, "cops/rails/redundant_travel_back");
}

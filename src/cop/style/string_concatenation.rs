//! Style/StringConcatenation — interpolate instead of `+`-concatenating strings.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod parts;
mod unescape;

use parts::{
    collect_parts, multiline, plain_string, plus_before_newline, replacement, topmost_plus,
    uncorrectable,
};

pub struct StringConcatenation;

const MSG: &str = "Prefer string interpolation to string concatenation.";

fn is_binary_plus(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "binary"
        && node
            .child_by_field_name("operator")
            .is_some_and(|o| node_bytes(source, o) == b"+")
}

/// Line-end concatenation belongs to Style/LineEndConcatenation.
fn line_end_concat(source: &SourceFile, node: Node<'_>, left: Node<'_>, right: Node<'_>) -> bool {
    plain_string(source, left)
        && plain_string(source, right)
        && multiline(source, node)
        && plus_before_newline(&source.as_bytes()[node.start_byte()..node.end_byte()])
}

fn interpolation_skipped(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    left: Node<'_>,
    right: Node<'_>,
    parts: &[Node<'_>],
) -> bool {
    // Line-end concatenation belongs to Style/LineEndConcatenation.
    if line_end_concat(source, node, left, right) {
        return true;
    }
    let conservative = config.get_str("Mode", "aggressive") == "conservative";
    conservative && parts.first().is_none_or(|p| !plain_string(source, *p))
}

fn chain_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Vec<Node<'a>>)> {
    let topmost = topmost_plus(source, node);
    let mut parts = Vec::new();
    collect_parts(source, topmost, &mut parts);
    // At least one plain string literal somewhere in the chain.
    if !parts.iter().any(|part| plain_string(source, *part)) {
        return None;
    }
    Some((topmost, parts))
}

fn concat_report(
    cop: &StringConcatenation,
    source: &SourceFile,
    topmost: Node<'_>,
    parts: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(topmost.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = topmost.end_byte() - topmost.start_byte();
    if let Some(corr) = corrections.as_deref_mut() {
        if correctable(source, parts) {
            corr.push(concat_correction(cop, source, topmost, parts));
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn correctable(source: &SourceFile, parts: &[Node<'_>]) -> bool {
    !parts.iter().any(|part| uncorrectable(source, *part))
}

fn concat_correction(
    cop: &StringConcatenation,
    source: &SourceFile,
    topmost: Node<'_>,
    parts: &[Node<'_>],
) -> Correction {
    Correction {
        start: topmost.start_byte(),
        end: topmost.end_byte(),
        replacement: replacement(source, parts),
        cop_name: cop.name(),
        cop_index: 0,
    }
}

impl Cop for StringConcatenation {
    fn name(&self) -> &'static str {
        "Style/StringConcatenation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_binary_plus(source, node) {
            return;
        }
        // Report only at the topmost `+` of the chain.
        if node
            .parent()
            .is_some_and(|parent| is_binary_plus(source, parent))
        {
            return;
        }
        let Some((left, right)) = node
            .child_by_field_name("left")
            .zip(node.child_by_field_name("right"))
        else {
            return;
        };
        let Some((topmost, parts)) = chain_parts(source, node) else {
            return;
        };
        if interpolation_skipped(source, node, config, left, right, &parts) {
            return;
        }
        concat_report(self, source, topmost, &parts, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StringConcatenation, "cops/style/string_concatenation");
}

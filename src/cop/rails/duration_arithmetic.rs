//! Rails/DurationArithmetic — don't add/subtract a duration with `Time.current`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DurationArithmetic;

const MSG: &str = "Do not add or subtract duration.";

const DURATIONS: &[&[u8]] = &[
    b"second",
    b"seconds",
    b"minute",
    b"minutes",
    b"hour",
    b"hours",
    b"day",
    b"days",
    b"week",
    b"weeks",
    b"fortnight",
    b"fortnights",
    b"month",
    b"months",
    b"year",
    b"years",
];

/// `Time` or `::Time` (constant with no outer scope).
fn is_time_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == b"Time",
        "scope_resolution" => {
            node.child_by_field_name("scope").is_none()
                && node
                    .child_by_field_name("name")
                    .is_some_and(|n| n.kind() == "constant" && node_bytes(source, n) == b"Time")
        }
        _ => false,
    }
}

/// `Time.zone` (receiver of `.now`).
fn is_time_zone_call(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "call"
        && call_method_name(source, node) == Some(b"zone")
        && node
            .child_by_field_name("receiver")
            .is_some_and(|r| is_time_const(source, r))
}

/// `Time.current` or `Time.zone.now` (both optionally `::`-prefixed).
fn is_time_current(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "call" {
        return false;
    }
    match call_method_name(source, node) {
        Some(b"current") => node
            .child_by_field_name("receiver")
            .is_some_and(|r| is_time_const(source, r)),
        Some(b"now") => node
            .child_by_field_name("receiver")
            .is_some_and(|r| is_time_zone_call(source, r)),
        _ => false,
    }
}

/// Literal duration like `1.hour` or `9.5.weeks`.
fn is_duration_literal(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "call" {
        return false;
    }
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if !DURATIONS.contains(&method) {
        return false;
    }
    match node.child_by_field_name("receiver") {
        None => true,
        Some(recv) => matches!(recv.kind(), "integer" | "float"),
    }
}

fn check_binary(
    cop: &DurationArithmetic,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some((operator, _, right)) = duration_operands(source, node) else {
        return;
    };
    let corrected = format!("{}{}", node_text_of(source, right), suffix_for(operator, source));
    emit_opt(
        cop,
        source,
        Some(Hit::node(node, MSG.to_string()).edit(node.start_byte(), node.end_byte(), corrected)),
        diagnostics,
        corrections,
    );
}

/// `op + duration` operands over a time-current left side.
fn duration_operands<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let operator = node.child_by_field_name("operator")?;
    if !matches!(node_bytes(source, operator), b"+" | b"-") {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    let right = node.child_by_field_name("right")?;
    (is_time_current(source, left) && is_duration_literal(source, right))
        .then_some((operator, left, right))
}

/// `.ago` for `-`, `.from_now` for `+`.
fn suffix_for(operator: Node<'_>, source: &SourceFile) -> &'static str {
    if node_bytes(source, operator) == b"-" { ".ago" } else { ".from_now" }
}

fn node_text_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

impl Cop for DurationArithmetic {
    fn name(&self) -> &'static str {
        "Rails/DurationArithmetic"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_binary(
            self,
            source,
            node,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DurationArithmetic, "cops/rails/duration_arithmetic");
}

//! Style/ComparableBetween — prefer `Comparable#between?` over logical
//! range comparisons.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ComparableBetween;

impl Cop for ComparableBetween {
    fn name(&self) -> &'static str {
        "Style/ComparableBetween"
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
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let op = anon_operator(source, node);
        if !matches!(op.as_deref(), Some(b"&&") | Some(b"and")) {
            return;
        }
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        let Some((min, max, value)) = between_parts(source, left, right) else {
            return;
        };
        let prefer = format!(
            "{}.between?({}, {})",
            node_text(source, value),
            node_text(source, min),
            node_text(source, max)
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Prefer `{prefer}` over logical comparison."),
        ));
    }
}

/// Decompose `(v >= min | min <= v)` + `(v <= max | max >= v)` in either
/// operand order, matching the value operand by source text.
fn between_parts<'a>(
    source: &'a SourceFile,
    left: Node<'a>,
    right: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let left_cmp = comparison(source, left)?;
    let right_cmp = comparison(source, right)?;
    // Each comparison: (left, right, op). A "min half" is (v >= min) or
    // (min <= v); a "max half" is (v <= max) or (max >= v).
    if let Some(result) = match_halves(source, left_cmp, right_cmp) {
        return Some(result);
    }
    match_halves(source, right_cmp, left_cmp)
}

fn match_halves<'a>(
    source: &'a SourceFile,
    first: (Node<'a>, Node<'a>, &'a [u8]),
    second: (Node<'a>, Node<'a>, &'a [u8]),
) -> Option<(Node<'a>, Node<'a>, Node<'a>)> {
    let (l1, r1, op1) = first;
    let (l2, r2, op2) = second;
    // min half from `first`, max half from `second`.
    let (value1, bound1) = if op1 == b">=" {
        (l1, r1)
    } else if op1 == b"<=" {
        (r1, l1)
    } else {
        return None;
    };
    let (value2, bound2) = if op2 == b"<=" {
        (l2, r2)
    } else if op2 == b">=" {
        (r2, l2)
    } else {
        return None;
    };
    if node_bytes(source, value1) != node_bytes(source, value2) {
        return None;
    }
    Some((bound1, bound2, value1))
}

/// Parse a comparison operand: returns (left, right, operator bytes).
fn comparison<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, &'a [u8])> {
    if node.kind() != "binary" {
        return None;
    }
    let op = anon_operator(source, node)?;
    if !matches!(op.as_slice(), b">=" | b"<=") {
        return None;
    }
    Some((
        node.child_by_field_name("left")?,
        node.child_by_field_name("right")?,
        match op.as_slice() {
            b">=" => b">=",
            _ => b"<=",
        },
    ))
}

fn anon_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ComparableBetween, "cops/style/comparable_between");
}

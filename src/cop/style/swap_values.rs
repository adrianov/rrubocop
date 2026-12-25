//! Style/SwapValues — parallel assignment instead of a temporary variable.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SwapValues;

fn assignment_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    // Parallel assignment targets are not simple swaps.
    if left.kind() == "left_assignment_list" {
        return None;
    }
    if !matches!(
        left.kind(),
        "identifier" | "instance_variable" | "class_variable" | "global_variable" | "constant"
    ) {
        return None;
    }
    let right = node.child_by_field_name("right")?;
    let _ = source;
    Some((left, right))
}

/// Next two named siblings after `stmt` (unwrapped from `body_statement`).
fn next_named_siblings<'a>(parent: Node<'a>, stmt: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = parent.walk();
    let mut after = false;
    let mut found: Vec<Node<'a>> = Vec::new();
    for child in parent.children(&mut cur) {
        if child.id() == stmt.id() {
            after = true;
            continue;
        }
        if after && child.is_named() {
            let inner = if child.kind() == "body_statement" {
                child.named_child(0).unwrap_or(child)
            } else {
                child
            };
            found.push(inner);
            if found.len() == 2 {
                break;
            }
        }
    }
    found
}

fn both_assignments(source: &SourceFile, x: Node<'_>, y: Node<'_>) -> bool {
    assignment_parts(source, x).is_some() && assignment_parts(source, y).is_some()
}

/// Next two sibling statements, unwrapped from their `body_statement`.
fn sibling_assignments<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let stmt = match node.parent() {
        Some(parent) if parent.kind() == "body_statement" => parent,
        _ => node,
    };
    let parent = stmt.parent()?;
    let found = next_named_siblings(parent, stmt);
    match found.as_slice() {
        [x, y] if both_assignments(source, *x, *y) => Some((*x, *y)),
        _ => None,
    }
}

/// `(lhs, rhs)` byte texts of an assignment-parts pair.
fn parts_text(source: &SourceFile, parts: (Node<'_>, Node<'_>)) -> (Vec<u8>, Vec<u8>) {
    (
        node_bytes(source, parts.0).to_vec(),
        node_bytes(source, parts.1).to_vec(),
    )
}

fn swapping<'a>(
    source: &'a SourceFile,
    tmp: Node<'a>,
    x: Node<'a>,
    y: Node<'a>,
) -> Option<(
    (Node<'a>, Node<'a>),
    (Node<'a>, Node<'a>),
    (Node<'a>, Node<'a>),
)> {
    let tmp_parts = assignment_parts(source, tmp)?;
    let x_parts = assignment_parts(source, x)?;
    let y_parts = assignment_parts(source, y)?;
    let (tmp_l, tmp_r) = parts_text(source, tmp_parts);
    let (x_l, x_r) = parts_text(source, x_parts);
    let (y_l, y_r) = parts_text(source, y_parts);
    if x_l == tmp_r && y_l == x_r && y_r == tmp_l {
        Some((tmp_parts, x_parts, y_parts))
    } else {
        None
    }
}

fn line_of(source: &SourceFile, offset: usize) -> usize {
    source.offset_to_line_col(offset).0
}

/// Whole-line span from the first assignment through the last.
fn whole_lines(source: &SourceFile, start: usize, end: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut lo = start;
    while lo > 0 && bytes[lo - 1] != b'\n' {
        lo -= 1;
    }
    let mut hi = end.min(bytes.len().saturating_sub(1));
    while hi < bytes.len() && bytes[hi] != b'\n' {
        hi += 1;
    }
    (lo, (hi + 1).min(bytes.len()))
}

fn swap_message(source: &SourceFile, x: Node<'_>, y: Node<'_>, replacement: &str) -> String {
    format!(
        "Replace this and assignments at lines {} and {} with `{replacement}`.",
        line_of(source, x.start_byte()),
        line_of(source, y.start_byte())
    )
}

fn push_swap_correction(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    y: Node<'_>,
    replacement: String,
    cop_name: &'static str,
) {
    let (start, end) = whole_lines(source, node.start_byte(), y.end_byte());
    corr.push(Correction {
        start,
        end,
        replacement,
        cop_name,
        cop_index: 0,
    });
}

fn swap_replacement(source: &SourceFile, x_parts: (Node<'_>, Node<'_>)) -> String {
    let text =
        |n: Node<'_>| String::from_utf8_lossy(&source.as_bytes()[n.start_byte()..n.end_byte()]);
    let (x_lhs, x_rhs) = (text(x_parts.0), text(x_parts.1));
    format!("{x_lhs}, {x_rhs} = {x_rhs}, {x_lhs}")
}

fn swap_report(
    cop: &SwapValues,
    source: &SourceFile,
    node: Node<'_>,
    x: Node<'_>,
    y: Node<'_>,
    tmp_parts: (Node<'_>, Node<'_>),
    x_parts: (Node<'_>, Node<'_>),
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let replacement = swap_replacement(source, x_parts);
    let msg = swap_message(source, x, y, &replacement);
    let (line, col) = source.offset_to_line_col(tmp_parts.0.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(corr) = corrections.as_deref_mut() {
        push_swap_correction(corr, source, node, y, replacement, cop.name());
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for SwapValues {
    fn name(&self) -> &'static str {
        "Style/SwapValues"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((x, y)) = sibling_assignments(source, node) else {
            return;
        };
        let Some((tmp_parts, x_parts, _y_parts)) = swapping(source, node, x, y) else {
            return;
        };
        swap_report(
            self,
            source,
            node,
            x,
            y,
            tmp_parts,
            x_parts,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SwapValues, "cops/style/swap_values");
}

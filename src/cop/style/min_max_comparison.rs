//! Style/MinMaxComparison — `[a, b].max` / `.min` vs compare ternaries.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MinMaxComparison;

fn unwrap(mut node: Node<'_>) -> Node<'_> {
    while matches!(
        node.kind(),
        "begin" | "parenthesized_statements" | "then" | "else" | "body_statement"
    ) {
        let mut cur = node.walk();
        node = node.named_children(&mut cur).next().unwrap_or(node);
    }
    node
}

fn rel_op(op: &[u8]) -> Option<&'static str> {
    match op {
        b">" => Some(">"),
        b">=" => Some(">="),
        b"<" => Some("<"),
        b"<=" => Some("<="),
        _ => None,
    }
}

fn binary_rel<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<&'static str> {
    let mut cur = cond.walk();
    rel_op(
        cond.children(&mut cur)
            .find(|c| !c.is_named())
            .map(|c| node_bytes(source, c))?,
    )
}

fn cmp_op<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<(Node<'a>, &'static str, Node<'a>)> {
    let cond = unwrap(cond);
    if cond.kind() != "binary" {
        return None;
    }
    let name = binary_rel(source, cond)?;
    Some((
        cond.child_by_field_name("left")?,
        name,
        cond.child_by_field_name("right")?,
    ))
}

fn same_expr(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    node_bytes(source, unwrap(a)) == node_bytes(source, unwrap(b))
}

fn if_branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    let alt = node.child_by_field_name("alternative")?;
    if alt.kind() == "elsif" {
        return None;
    }
    let (lhs, op, rhs) = cmp_op(source, node.child_by_field_name("condition")?)?;
    let cons = node.child_by_field_name("consequence")?;
    let (then_b, else_b) = if node.kind() == "unless" {
        (alt, cons)
    } else {
        (cons, alt)
    };
    Some((lhs, op, rhs, then_b, else_b))
}

fn ternary_branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    let (lhs, op, rhs) = cmp_op(source, node.child_by_field_name("condition")?)?;
    Some((
        lhs,
        op,
        rhs,
        node.child_by_field_name("consequence")?,
        node.child_by_field_name("alternative")?,
    ))
}

fn branches<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Node<'a>, Node<'a>, Node<'a>)> {
    match node.kind() {
        "conditional" => ternary_branches(source, node),
        "if" | "unless" => if_branches(source, node),
        _ => None,
    }
}

fn preferred(
    op: &str,
    source: &SourceFile,
    lhs: Node<'_>,
    rhs: Node<'_>,
    then_b: Node<'_>,
    else_b: Node<'_>,
) -> Option<&'static str> {
    let greater = matches!(op, ">" | ">=");
    let less = matches!(op, "<" | "<=");
    if same_expr(source, lhs, then_b) && same_expr(source, rhs, else_b) {
        return Some(if greater { "max" } else { "min" });
    }
    if same_expr(source, lhs, else_b) && same_expr(source, rhs, then_b) {
        return Some(if less { "max" } else { "min" });
    }
    None
}

impl Cop for MinMaxComparison {
    fn name(&self) -> &'static str {
        "Style/MinMaxComparison"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "conditional"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((lhs, op, rhs, then_b, else_b)) = branches(source, node) else {
            return;
        };
        let Some(pick) = preferred(op, source, lhs, rhs, then_b, else_b) else {
            return;
        };
        let replacement = format!("[{}, {}].{pick}", node_text(source, lhs), node_text(source, rhs));
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, format!("Use `{replacement}` instead."));
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MinMaxComparison, "cops/style/min_max_comparison");
}

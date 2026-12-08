//! Style/ConditionalAssignment — assign from conditional return value.
//!
//! Implements default `EnforcedStyle: assign_to_condition` for `if`/`unless`
//! with matching single-line branch assignments. Skips `case`/`case_match`
//! and `assign_inside_condition`.

use tree_sitter::Node;

use crate::cop::shared::{child_kind, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ConditionalAssignment;

const MSG: &str = "Use the return of the conditional for variable assignment and comparison.";

impl Cop for ConditionalAssignment {
    fn name(&self) -> &'static str {
        "Style/ConditionalAssignment"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "assign_to_condition") != "assign_to_condition" {
            return;
        }
        if !matches_assign_to_condition(source, node, config) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

fn matches_assign_to_condition(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    // RuboCop only flags when a final `else` is present (elsif alone is not enough).
    if !has_else_branch(node) {
        return false;
    }
    let branches = branch_bodies(node);
    if branches.len() < 2 {
        return false;
    }
    if skip_multiline(config, &branches) {
        return false;
    }
    matching_assign_tails(source, &branches)
}

fn has_else_branch(node: Node<'_>) -> bool {
    let mut cur = Some(node);
    while let Some(n) = cur {
        if let Some(elsif) = child_kind(n, "elsif") {
            cur = Some(elsif);
            continue;
        }
        return child_kind(n, "else").is_some();
    }
    false
}

fn skip_multiline(config: &CopConfig, branches: &[Node<'_>]) -> bool {
    config.get_bool("SingleLineConditionsOnly", true) && branches.iter().any(|b| multi_stmt(*b))
}

fn matching_assign_tails(source: &SourceFile, branches: &[Node<'_>]) -> bool {
    let tails: Vec<_> = branches.iter().map(|b| tail_of(*b)).collect();
    let Some(first_lhs) = assign_lhs(source, tails[0]) else {
        return false;
    };
    tails
        .iter()
        .all(|t| same_lhs_assign(source, *t, &first_lhs, tails[0].kind()))
}

fn same_lhs_assign(source: &SourceFile, node: Node<'_>, want: &str, kind: &str) -> bool {
    node.kind() == kind && assign_lhs(source, node).as_deref() == Some(want)
}

fn branch_bodies<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    if let Some(t) = then_body(node) {
        out.push(t);
    }
    collect_else_bodies(node, &mut out);
    out
}

fn collect_else_bodies<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if let Some(elsif) = child_kind(node, "elsif") {
        if let Some(t) = then_body(elsif) {
            out.push(t);
        }
        collect_else_bodies(elsif, out);
        return;
    }
    let Some(else_n) = child_kind(node, "else") else {
        return;
    };
    let Some(body) = else_content(else_n) else {
        return;
    };
    if body.kind() == "elsif" {
        if let Some(t) = then_body(body) {
            out.push(t);
        }
        collect_else_bodies(body, out);
    } else {
        out.push(body);
    }
}

fn then_body(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("consequence")
        .or_else(|| child_kind(node, "then"))
}

fn else_content(else_n: Node<'_>) -> Option<Node<'_>> {
    let mut cur = else_n.walk();
    let kids: Vec<_> = else_n
        .named_children(&mut cur)
        .filter(|c| c.kind() != "else")
        .collect();
    match kids.len() {
        0 => None,
        1 => Some(kids[0]),
        _ => Some(else_n),
    }
}

fn multi_stmt(node: Node<'_>) -> bool {
    if matches!(node.kind(), "begin" | "body_statement") {
        return true;
    }
    if matches!(node.kind(), "then" | "else") {
        let mut cur = node.walk();
        return node
            .named_children(&mut cur)
            .filter(|c| !matches!(c.kind(), "then" | "else"))
            .count()
            > 1;
    }
    false
}

fn tail_of(node: Node<'_>) -> Node<'_> {
    if matches!(node.kind(), "then" | "else" | "begin" | "body_statement") {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .filter(|c| !matches!(c.kind(), "then" | "else"))
            .last()
            .unwrap_or(node)
    } else {
        node
    }
}

fn assign_lhs(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "assignment" => plain_lhs(source, node),
        "operator_assignment" => op_lhs(source, node),
        _ => None,
    }
}

fn plain_lhs(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let left = node.child_by_field_name("left")?;
    Some(String::from_utf8_lossy(node_bytes(source, left)).into_owned())
}

fn op_lhs(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let left = node.child_by_field_name("left").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur).next()
    })?;
    let op = op_token(source, node)?;
    Some(format!(
        "{} {}",
        String::from_utf8_lossy(node_bytes(source, left)),
        String::from_utf8_lossy(node_bytes(source, op))
    ))
}

fn op_token<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && node_bytes(source, *c).ends_with(b"="))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ConditionalAssignment, "cops/style/conditional_assignment");
}

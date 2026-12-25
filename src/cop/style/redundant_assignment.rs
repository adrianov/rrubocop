//! Style/RedundantAssignment — `x = foo; x` before returning.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/redundant_assignment.rb

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantAssignment;

const MSG: &str = "Redundant assignment before returning detected.";

const BRANCH_KINDS: &[&str] = &["if", "unless", "case", "case_match", "rescue", "ensure", "elsif"];

/// Named statements of a statement list, comments excluded.
fn stmts(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect()
}

/// `(… (lvasgn name expr) (lvar name))` over a statement list — the assignment node.
fn redundant_assignment<'a>(
    source: &'a SourceFile,
    stmt_list: Node<'a>,
) -> Option<Node<'a>> {
    let kids = stmts(stmt_list);
    redundant_assignment_span(source, &kids)
}

/// Tail check over a heterogeneous statement list (method-entry virtual list).
fn redundant_assignment_span<'a>(source: &'a SourceFile, kids: &[Node<'a>]) -> Option<Node<'a>> {
    if kids.len() < 2 {
        return None;
    }
    let asgn = kids[kids.len() - 2];
    let lvar = kids[kids.len() - 1];
    if asgn.kind() != "assignment" || lvar.kind() != "identifier" {
        return None;
    }
    let left = asgn.child_by_field_name("left")?;
    if left.kind() != "identifier" || node_bytes(source, left) != node_bytes(source, lvar) {
        return None;
    }
    Some(asgn)
}

/// Owned span data so hits survive the recursive walk.
struct Hit {
    rhs: Option<String>,
    lvar_span: (usize, usize),
    start: usize,
    end: usize,
}

fn offense(source: &SourceFile, asgn: Node<'_>, lvar: Node<'_>) -> Hit {
    let rhs = asgn
        .child_by_field_name("right")
        .map(|r| String::from_utf8_lossy(node_bytes(source, r)).into_owned());
    Hit {
        rhs,
        lvar_span: (lvar.start_byte(), lvar.end_byte()),
        start: asgn.start_byte(),
        end: asgn.end_byte(),
    }
}

fn check_branch(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    match node.kind() {
        "case" => check_case(source, node, hits),
        "case_match" => check_case_match(source, node, hits),
        "if" | "elsif" | "unless" => check_if(source, node, hits),
        "rescue" => check_rescue(source, node, hits),
        "ensure" => {
            for child in stmts(node) {
                if child.kind() == "then" {
                    check_branch(source, child, hits);
                }
            }
        }
        _ => check_begin(source, node, hits),
    }
}

fn check_rescue(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    // Reference recurses into every child (handler bodies, else clause,
    // nested rescues; exception-class nodes are inert statement lists).
    for child in stmts(node) {
        check_branch(source, child, hits);
    }
}

fn check_case(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    for child in stmts(node) {
        if child.kind() == "when" {
            for sub in stmts(child) {
                if sub.kind() == "then" {
                    check_branch(source, sub, hits);
                }
            }
        }
    }
    check_else_clause(source, node, hits);
}

fn check_case_match(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    for child in stmts(node) {
        if child.kind() == "in_clause" {
            for sub in stmts(child) {
                if sub.kind() == "then" {
                    check_branch(source, sub, hits);
                }
            }
        }
    }
    check_else_clause(source, node, hits);
}

fn check_else_clause(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    let mut cur = node.walk();
    if let Some(els) = node
        .children(&mut cur)
        .find(|c| c.is_named() && c.kind() == "else")
    {
        check_branch(source, els, hits);
    }
}

fn check_if(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    // Modifier and ternary forms never dispatch here (`if_modifier`/`conditional`).
    let Some(then) = node.child_by_field_name("consequence") else {
        return;
    };
    check_branch(source, then, hits);
    let Some(alt) = node.child_by_field_name("alternative") else {
        return;
    };
    check_branch(source, alt, hits);
}

fn check_begin(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    let kids = stmts(node);
    if let Some(asgn) = redundant_assignment(source, node) {
        let lvar = kids[kids.len() - 1];
        hits.push(offense(source, asgn, lvar));
        return;
    }
    // Reference: only the last statement is recursed into.
    if let Some(last) = kids.last() {
        if BRANCH_KINDS.contains(&last.kind()) {
            check_branch(source, *last, hits);
        }
    }
}

fn check_def(source: &SourceFile, node: Node<'_>, hits: &mut Vec<Hit>) {
    let Some(body) = node.child_by_field_name("body") else {
        return;
    };
    // `body_statement` is tree-sitter's statement list — parser's `begin`.
    // Method-level rescue/ensure sit inside it, matching the reference's
    // virtual statement-list treatment.
    if body.kind() == "body_statement" {
        check_begin(source, body, hits);
    } else {
        check_branch(source, body, hits);
    }
}

impl Cop for RedundantAssignment {
    fn name(&self) -> &'static str {
        "Style/RedundantAssignment"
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
        let mut hits = Vec::new();
        check_def(source, node, &mut hits);
        for hit in hits {
            let (line, col) = source.offset_to_line_col(hit.start);
            let mut diag = self.diagnostic(source, line, col, MSG.to_string());
            diag.highlight_length = hit.end - hit.start;
            if let Some(text) = &hit.rhs {
                if push_replace(
                    &mut corrections,
                    hit.start,
                    hit.end,
                    text.clone(),
                    self.name(),
                ) {
                    diag.corrected = true;
                }
            }
            let (s, e) = hit.lvar_span;
            push_replace(&mut corrections, s, e, "", self.name());
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantAssignment, "cops/style/redundant_assignment");
}

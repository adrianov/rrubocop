//! RSpec/ImplicitBlockExpectation — block subjects with `is_expected`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_group,
};
use crate::cop::shared::{call_method_name, call_receiver, is_const_named, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ImplicitBlockExpectation;

const MSG: &str = "Avoid implicit block expectations.";

fn lambda_stmt(source: &SourceFile, stmt: Node<'_>) -> bool {
    if stmt.kind() == "lambda" {
        return true;
    }
    if !matches!(stmt.kind(), "call" | "command") {
        return false;
    }
    if call_receiver(stmt).is_none()
        && matches!(call_method_name(source, stmt), Some(b"proc" | b"lambda"))
    {
        return true;
    }
    call_receiver(stmt).is_some_and(|r| is_const_named(source, r, b"Proc"))
        && call_method_name(source, stmt) == Some(b"new")
}

fn body_stmt(body: Node<'_>) -> Option<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur).find(|n| n.kind() != "comment")
    } else {
        Some(body)
    }
}

fn subject_lambda(source: &SourceFile, stmt: Node<'_>) -> bool {
    call_method_name(source, stmt) == Some(b"subject")
        && call_block(stmt)
            .and_then(block_body)
            .and_then(body_stmt)
            .is_some_and(|s| lambda_stmt(source, s))
}

fn group_stmts(body: Node<'_>) -> Vec<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .filter(|n| n.kind() != "comment")
            .collect()
    } else {
        vec![body]
    }
}

fn lambda_subject_in_ancestors(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        if matches!(p.kind(), "call" | "command") && bare_rspec_call(source, p).is_some_and(is_group)
        {
            if let Some(body) = call_block(p).and_then(block_body) {
                let stmts = group_stmts(body);
                if stmts.iter().any(|s| subject_lambda(source, *s)) {
                    return true;
                }
            }
        }
        cur = p.parent();
    }
    false
}

fn implicit_target<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if let Some(recv) = call_receiver(node) {
        if recv.kind() == "identifier" {
            let b = node_bytes(source, recv);
            if matches!(b, b"is_expected" | b"should" | b"should_not") {
                return Some(recv);
            }
        }
    }
    if call_receiver(node).is_none()
        && call_method_name(source, node)
            .is_some_and(|n| matches!(n, b"is_expected" | b"should" | b"should_not"))
    {
        return Some(method_node(node).unwrap_or(node));
    }
    None
}

impl Cop for ImplicitBlockExpectation {
    fn name(&self) -> &'static str {
        "RSpec/ImplicitBlockExpectation"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(at) = implicit_target(source, node) else {
            return;
        };
        // Only flag on the `to`/`should` call once (prefer receiver of runner)
        if call_method_name(source, node)
            .is_some_and(|m| matches!(m, b"to" | b"not_to" | b"to_not"))
            || (call_receiver(node).is_none()
                && call_method_name(source, node)
                    .is_some_and(|n| matches!(n, b"should" | b"should_not")))
        {
            if !lambda_subject_in_ancestors(source, node) {
                return;
            }
            let (line, col) = source.offset_to_line_col(at.start_byte());
            diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ImplicitBlockExpectation,
        "cops/rspec/implicit_block_expectation"
    );
}

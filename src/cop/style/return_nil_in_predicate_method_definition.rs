//! Style/ReturnNilInPredicateMethodDefinition — predicates must not return nil.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, named_kids};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReturnNilInPredicateMethodDefinition;

const MSG: &str = "Return `false` instead of `nil` in predicate methods.";

impl Cop for ReturnNilInPredicateMethodDefinition {
    fn name(&self) -> &'static str {
        "Style/ReturnNilInPredicateMethodDefinition"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(name) = call_method_name(source, node) else {
            return;
        };
        if !name.ends_with(b"?") || method_allowed(config, name) {
            return;
        }
        let Some(body) = node.child_by_field_name("body") else {
            return;
        };
        scan_returns(self, source, body, diagnostics);
        handle_implicit(self, source, body, diagnostics);
    }
}

fn method_allowed(config: &CopConfig, name: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(name) else {
        return false;
    };
    match config.options.get("AllowedMethods") {
        Some(v) => v
            .as_sequence()
            .is_some_and(|items| items.iter().any(|i| i.as_str() == Some(s))),
        None => false,
    }
}

fn scan_returns(
    cop: &ReturnNilInPredicateMethodDefinition,
    source: &SourceFile,
    body: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    walk(body, &mut |n| {
        if n.kind() == "return" && return_nil(n) {
            push(cop, source, n, diagnostics);
        }
    });
}

fn return_nil(node: Node<'_>) -> bool {
    // tree-sitter nests a bare `return` token node inside the statement node
    if node.parent().is_some_and(|p| p.kind() == "return") {
        return false;
    }
    let kids = named_kids(node);
    if kids.is_empty() {
        return true;
    }
    if kids.len() != 1 {
        return false;
    }
    let only = kids[0];
    only.kind() == "nil"
        || (only.kind() == "argument_list" && {
            let inner = named_kids(only);
            inner.len() == 1 && inner[0].kind() == "nil"
        })
}

fn handle_implicit(
    cop: &ReturnNilInPredicateMethodDefinition,
    source: &SourceFile,
    body: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(n) = last_of_type(body, "if") {
        handle_if(cop, source, n, diagnostics);
    }
    if let Some(n) = last_of_type(body, "nil") {
        push(cop, source, n, diagnostics);
    }
}

fn handle_if(
    cop: &ReturnNilInPredicateMethodDefinition,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if let Some(b) = if_branch(node, "consequence", "then") {
        handle_implicit(cop, source, unwrap_then(b), diagnostics);
    }
    if let Some(b) = if_branch(node, "alternative", "else") {
        handle_implicit(cop, source, unwrap_else(b), diagnostics);
    }
}

fn if_branch<'a>(node: Node<'a>, field: &str, kind: &str) -> Option<Node<'a>> {
    node.child_by_field_name(field).or_else(|| {
        let mut cur = node.walk();
        node.children(&mut cur).find(|c| c.kind() == kind)
    })
}

fn unwrap_then(node: Node<'_>) -> Node<'_> {
    if node.kind() == "then" {
        named_kids(node).last().copied().unwrap_or(node)
    } else {
        node
    }
}

fn unwrap_else(node: Node<'_>) -> Node<'_> {
    if node.kind() == "else" {
        named_kids(node).last().copied().unwrap_or(node)
    } else {
        node
    }
}

fn last_of_type<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    if matches!(node.kind(), "body_statement" | "begin" | "then" | "else") {
        return named_kids(node).last().copied().filter(|n| n.kind() == kind);
    }
    None
}

fn walk(node: Node<'_>, f: &mut impl FnMut(Node<'_>)) {
    f(node);
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk(child, f);
    }
}

fn push(
    cop: &ReturnNilInPredicateMethodDefinition,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ReturnNilInPredicateMethodDefinition,
        "cops/style/return_nil_in_predicate_method_definition"
    );
}

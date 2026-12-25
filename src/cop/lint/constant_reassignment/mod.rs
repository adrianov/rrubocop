//! Lint/ConstantReassignment — `NAME = value` assigned twice in one namespace.

mod naming;

use std::collections::HashSet;

use naming::{
    ancestor_namespaces, fully_qualified_key, is_const_branch, removed_constant, removed_key,
    short_name, text,
};
use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct ConstantReassignment;

fn method_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    node.child_by_field_name("method").map(|m| text(source, m))
}

fn is_const_left(node: Node<'_>) -> bool {
    node.child_by_field_name("left")
        .map(is_const_branch)
        .unwrap_or(false)
}

fn is_freeze_call(source: &SourceFile, node: Node<'_>) -> bool {
    method_name(source, node).as_deref() == Some("freeze")
}

fn is_literal_kind(kind: &str) -> bool {
    matches!(
        kind,
        "string" | "integer" | "float" | "simple_symbol" | "symbol" | "delimited_symbol"
            | "true" | "false" | "nil" | "array" | "hash" | "range" | "regex"
    )
}

/// Ancestor chain must hold only class/module bodies, literals, sibling
/// constant assignments or `.freeze` calls (RuboCop `simple_assignment?`).
fn simple_assignment(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        match p.kind() {
            "class" | "module" | "program" => return true,
            "begin" | "parenthesized_statements" | "body_statement" => cur = p.parent(),
            "assignment" if is_const_left(p) => cur = p.parent(),
            "call" if is_freeze_call(source, p) => cur = p.parent(),
            k if is_literal_kind(k) => cur = p.parent(),
            _ => return false,
        }
    }
    true
}

/// Every namespace segment of the path is a const / cbase / `self`.
fn fixed_constant_path(mut cur: Option<Node<'_>>) -> bool {
    while let Some(n) = cur {
        match n.kind() {
            "constant" | "self" => return true,
            "scope_resolution" => cur = n.child_by_field_name("scope"),
            _ => return false,
        }
    }
    true
}

fn assignable_path(left: Node<'_>) -> bool {
    match left.kind() {
        "constant" => true,
        "scope_resolution" => fixed_constant_path(left.child_by_field_name("scope")),
        _ => false,
    }
}

fn check_assignment(
    source: &SourceFile,
    node: Node<'_>,
    seen: &mut HashSet<String>,
    cop: &ConstantReassignment,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let left = node.child_by_field_name("left").unwrap_or(node);
    if !assignable_path(left) || !simple_assignment(source, node) {
        return;
    }
    let name = short_name(source, left);
    if seen.insert(assignment_key(source, node, left, &name)) {
        return;
    }
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let message = format!("Constant `{name}` is already assigned in this namespace.");
    diagnostics.push(cop.diagnostic(source, line, col, message));
}

fn assignment_key(
    source: &SourceFile,
    node: Node<'_>,
    left: Node<'_>,
    name: &str,
) -> String {
    let ancestors = ancestor_namespaces(source, node);
    fully_qualified_key(source, left, &ancestors, name)
}

fn check_remove_const(
    source: &SourceFile,
    node: Node<'_>,
    seen: &mut HashSet<String>,
) {
    if method_name(source, node).as_deref() != Some("remove_const") {
        return;
    }
    let Some(constant) = removed_constant(source, node) else {
        return;
    };
    let ancestors = ancestor_namespaces(source, node);
    if ancestors.is_empty() {
        return;
    }
    seen.remove(&removed_key(&ancestors, &constant));
}

fn walk(
    source: &SourceFile,
    node: Node<'_>,
    seen: &mut HashSet<String>,
    cop: &ConstantReassignment,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match node.kind() {
        "assignment" if is_const_left(node) => {
            check_assignment(source, node, seen, cop, diagnostics);
        }
        "call" => check_remove_const(source, node, seen),
        _ => {}
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk(source, child, seen, cop, diagnostics);
    }
}

impl Cop for ConstantReassignment {
    fn name(&self) -> &'static str {
        "Lint/ConstantReassignment"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut seen = HashSet::new();
        walk(source, tree.root_node(), &mut seen, self, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ConstantReassignment, "cops/lint/constant_reassignment");
}

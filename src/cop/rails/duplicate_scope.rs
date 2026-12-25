//! Rails/DuplicateScope — multiple scopes with the same `where` clause.

use std::collections::HashMap;

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::{argument_nodes, call_method_name, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

pub struct DuplicateScope;

const MSG: &str = "Multiple scopes share this same where clause.";

fn body_children<'a>(class_node: Node<'a>) -> Vec<Node<'a>> {
    let Some(body) = class_node.child_by_field_name("body") else {
        return Vec::new();
    };
    if body.kind() == "body_statement" {
        let mut cur = body.walk();
        return body.named_children(&mut cur).collect();
    }
    vec![body]
}

/// Bare `scope ...` declaration with everything after the name (structural key).
fn scope_args<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<String> {
    if node.kind() != "call" || node.child_by_field_name("receiver").is_some() {
        return None;
    }
    if call_method_name(source, node) != Some(b"scope") {
        return None;
    }
    // `scope :x do … end` — RuboCop's AST wraps the send in a block node, so
    // it never reaches `class_send_nodes`; skip these block-form scopes too.
    if node.children(&mut node.walk()).any(|c| matches!(c.kind(), "block" | "do_block")) {
        return None;
    }
    let args = argument_nodes(node);
    if args.is_empty() {
        return None;
    }
    Some(join_args(source, &args[1..]))
}

/// Comma-joined text of the option arguments.
fn join_args(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(",")
}

fn check_class(
    cop: &DuplicateScope,
    source: &SourceFile,
    class_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut groups: HashMap<String, Vec<Node<'_>>> = HashMap::new();
    for node in body_children(class_node) {
        if let Some(key) = scope_args(source, node) {
            groups.entry(key).or_default().push(node);
        }
    }
    let mut keys: Vec<String> = groups.keys().cloned().collect();
    keys.sort();
    for key in keys {
        for node in duplicated(&groups, &key) {
            emit(
                cop,
                source,
                Hit::node(*node, MSG.to_string()),
                diagnostics,
                corrections,
            );
        }
    }
}

/// Nodes sharing a `key` that appears more than once.
fn duplicated<'a>(groups: &'a HashMap<String, Vec<Node<'a>>>, key: &str) -> &'a [Node<'a>] {
    let nodes = &groups[key];
    if nodes.len() > 1 { nodes } else { &[] }
}

impl Cop for DuplicateScope {
    fn name(&self) -> &'static str {
        "Rails/DuplicateScope"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_class(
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
    crate::cop_fixture_tests!(DuplicateScope, "cops/rails/duplicate_scope");
}

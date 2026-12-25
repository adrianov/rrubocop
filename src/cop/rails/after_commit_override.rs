//! Rails/AfterCommitOverride — one `after_*_commit :name` per model.

use std::collections::HashSet;

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AfterCommitOverride;

const CALLBACKS: &[&[u8]] = &[
    b"after_commit",
    b"after_create_commit",
    b"after_update_commit",
    b"after_save_commit",
    b"after_destroy_commit",
];

fn named_symbol(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let arg = argument_nodes(node).first().copied()?;
    if arg.kind() != "simple_symbol" {
        return None;
    }
    let text = node_bytes(source, arg);
    let name = text.strip_prefix(b":").unwrap_or(text);
    Some(String::from_utf8_lossy(name).into_owned())
}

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

fn check_class(
    cop: &AfterCommitOverride,
    source: &SourceFile,
    class_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut seen: HashSet<String> = HashSet::new();
    for node in body_children(class_node) {
        if !matches!(node.kind(), "call" | "command" | "command_call") {
            continue;
        }
        let Some(method) = call_method_name(source, node) else {
            continue;
        };
        if !CALLBACKS.contains(&method) {
            continue;
        }
        let Some(name) = named_symbol(source, node) else {
            continue;
        };
        if seen.contains(&name) {
            let msg =
                format!("There can only be one `after_*_commit :{name}` hook defined for a model.");
            emit(
                cop,
                source,
                Hit::node(node, msg),
                diagnostics,
                corrections,
            );
        } else {
            seen.insert(name);
        }
    }
}

impl Cop for AfterCommitOverride {
    fn name(&self) -> &'static str {
        "Rails/AfterCommitOverride"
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
    crate::cop_fixture_tests!(AfterCommitOverride, "cops/rails/after_commit_override");
}

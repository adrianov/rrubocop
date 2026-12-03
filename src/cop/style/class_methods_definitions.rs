//! Style/ClassMethodsDefinitions — `def self` vs `class << self`.
//!
//! Implements default `EnforcedStyle: def_self` only (`self_class` skipped).

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&crate::parse::source::SourceFile, tree_sitter::Node<'_>, &crate::cop::CopConfig) -> bool =
    crate::cop::style::heuristics::matches_class_methods_definitions;

pub struct ClassMethodsDefinitions;

const MSG_SCLASS: &str = "Do not define public methods within class << self.";

impl Cop for ClassMethodsDefinitions {
    fn name(&self) -> &'static str {
        "Style/ClassMethodsDefinitions"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["singleton_class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "def_self") != "def_self" {
            return;
        }
        if !offensive_sclass(source, node) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG_SCLASS.to_string()));
    }
}

fn offensive_sclass(source: &SourceFile, node: Node<'_>) -> bool {
    if !sclass_self(node) {
        return false;
    }
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    !method_defs(body).is_empty() && !has_non_public(source, body)
}

fn sclass_self(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).any(|c| c.kind() == "self")
}

fn method_defs<'a>(body: Node<'a>) -> Vec<Node<'a>> {
    match body.kind() {
        "method" => vec![body],
        "body_statement" | "begin" => {
            let mut cur = body.walk();
            body.named_children(&mut cur)
                .filter(|c| c.kind() == "method")
                .collect()
        }
        _ => Vec::new(),
    }
}

fn has_non_public(source: &SourceFile, body: Node<'_>) -> bool {
    let mut cur = body.walk();
    body.named_children(&mut cur).any(|c| visibility_marker(source, c))
}

fn visibility_marker(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "identifier" => matches!(node_bytes(source, node), b"private" | b"protected"),
        "call" => node
            .child_by_field_name("method")
            .or_else(|| node.child_by_field_name("name"))
            .is_some_and(|m| matches!(node_bytes(source, m), b"private" | b"protected")),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ClassMethodsDefinitions,
        "cops/style/class_methods_definitions"
    );
}

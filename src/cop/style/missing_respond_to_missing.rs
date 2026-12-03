//! Style/MissingRespondToMissing — pair `method_missing` with `respond_to_missing?`.

use tree_sitter::Node;

use crate::cop::shared::{for_each_descendant, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MissingRespondToMissing;

const MSG: &str = "When using `method_missing`, define `respond_to_missing?`.";

fn def_kind(node: Node<'_>) -> &'static str {
    if node.kind() == "singleton_method" {
        "singleton_method"
    } else {
        "method"
    }
}

fn method_missing_name(source: &SourceFile, node: Node<'_>) -> bool {
    node.child_by_field_name("name")
        .is_some_and(|n| node_bytes(source, n) == b"method_missing")
}

fn respond_to_missing_def(source: &SourceFile, node: Node<'_>) -> bool {
    if method_missing_name(source, node) {
        return false;
    }
    if node
        .child_by_field_name("name")
        .is_some_and(|n| node_bytes(source, n) == b"respond_to_missing?")
    {
        return true;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur).next().is_some_and(|c| {
        c.kind() == "method" && respond_to_missing_def(source, c)
    })
}

fn respond_to_missing_in(source: &SourceFile, scope: Node<'_>, kind: &str) -> bool {
    let mut found = false;
    for_each_descendant(scope, |n| {
        if n.kind() == kind && respond_to_missing_def(source, n) {
            found = true;
        }
    });
    found
}

impl Cop for MissingRespondToMissing {
    fn name(&self) -> &'static str {
        "Style/MissingRespondToMissing"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !method_missing_name(source, node) {
            return;
        }
        let Some(scope) = node.parent().and_then(|p| p.parent()) else {
            return;
        };
        if respond_to_missing_in(source, scope, def_kind(node)) {
            return;
        }
        let (line, col) = source.offset_to_line_col(
            node.child_by_field_name("name")
                .unwrap_or(node)
                .start_byte(),
        );
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MissingRespondToMissing,
        "cops/style/missing_respond_to_missing"
    );
}
//! Rails/IgnoredColumnsAssignment — `+=` over overriding `ignored_columns =`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct IgnoredColumnsAssignment;

const MSG: &str = "Use `+=` instead of `=`.";

/// The plain `=` anon token (assignment nodes carry no field for it).
fn assign_operator<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"=")
}

/// Setter assignment LHS `self.ignored_columns` / `Model.ignored_columns` —
/// tree-sitter drops the trailing `=` from the method name.
fn ignored_columns_lhs<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "assignment" {
        return None;
    }
    let left = node.child_by_field_name("left")?;
    if call_receiver(left).is_none() || call_method_name(source, left) != Some(b"ignored_columns") {
        return None;
    }
    Some(left)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    ignored_columns_lhs(source, node)?;
    let operator = assign_operator(source, node)?;
    Some(
        Hit::new(operator.start_byte(), operator.end_byte(), MSG.to_string())
            .edit(operator.start_byte(), operator.end_byte(), "+="),
    )
}

impl Cop for IgnoredColumnsAssignment {
    fn name(&self) -> &'static str {
        "Rails/IgnoredColumnsAssignment"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["assignment"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IgnoredColumnsAssignment, "cops/rails/ignored_columns_assignment");
}

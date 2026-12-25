//! Rails/WhereNotWithMultipleConditions — `where.not` with multiple keys.
//!
//! Reference: rubocop-rails 2.32.0 Rails/WhereNotWithMultipleConditions.
//! Rails 6.1 flipped the semantics: multiple keys now negate the whole AND
//! conjunction instead of each condition, so prefer a SQL statement.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WhereNotWithMultipleConditions;

const MSG: &str = "Use a SQL statement instead of `where.not` with multiple conditions.";

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn method_is(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    is_call_kind(node.kind()) && call_method_name(source, node) == Some(name)
}

fn pair_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "pair")
        .collect()
}

/// `multiple_arguments_hash?` — two+ conditions, or a single pair whose value
/// is itself a multi-condition hash (`posts: { a: 1, b: 2 }`).
fn multiple_arguments_hash(node: Node<'_>) -> bool {
    match node.kind() {
        "hash" => multi_hash(node),
        // Keyword args reach us as bare `pair`s; the siblings live on the parent.
        "pair" => node.parent().is_some_and(multi_hash),
        _ => false,
    }
}

fn multi_hash(node: Node<'_>) -> bool {
    let pairs = pair_children(node);
    if pairs.len() >= 2 {
        return true;
    }
    pairs
        .first()
        .and_then(|p| p.child_by_field_name("value"))
        .filter(|v| v.kind() == "hash")
        .is_some_and(|h| multiple_arguments_hash(h))
}

fn where_not_receiver<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"not") {
        return None;
    }
    let receiver = call_receiver(node)?;
    method_is(source, receiver, b"where").then_some(receiver)
}

fn multi_condition_arg(first: Node<'_>) -> bool {
    matches!(first.kind(), "hash" | "pair") && multiple_arguments_hash(first)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let receiver = where_not_receiver(source, node)?;
    let first = *crate::cop::shared::argument_nodes(node).first()?;
    if !multi_condition_arg(first) {
        return None;
    }
    let where_sel = crate::cop::shared::method_node(receiver)?;
    Some(Hit::new(where_sel.start_byte(), node.end_byte(), MSG.to_string()))
}

impl Cop for WhereNotWithMultipleConditions {
    fn name(&self) -> &'static str {
        "Rails/WhereNotWithMultipleConditions"
    }

    fn default_severity(&self) -> crate::diagnostic::Severity {
        crate::diagnostic::Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        WhereNotWithMultipleConditions,
        "cops/rails/where_not_with_multiple_conditions"
    );
}

//! Style/CombinableDefined — successive `defined?` calls joined by `&&`
//! that can be combined into a single call.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CombinableDefined;

impl Cop for CombinableDefined {
    fn name(&self) -> &'static str {
        "Style/CombinableDefined"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_and_operator(source, node) {
            return;
        }
        if !has_redundant_subject(source, &chain_subjects(source, node).unwrap_or_default()) {
            return;
        }
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            "Combine nested `defined?` calls.".to_string(),
        ));
    }
}

fn is_and_operator(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(
        anon_operator(source, node).as_deref(),
        Some(b"&&") | Some(b"and")
    )
}

/// Subjects of the chain, when every leaf is a `defined?` call.
fn chain_subjects<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let mut leaves = Vec::new();
    collect_leaves(node, &mut leaves);
    if !leaves.iter().all(|l| is_defined_call(source, *l)) {
        return None;
    }
    Some(leaves.iter().filter_map(|l| defined_subject(*l)).collect())
}

/// A subject is redundant when it equals another subject's namespace.
fn has_redundant_subject(source: &SourceFile, subjects: &[Node<'_>]) -> bool {
    let namespaces: Vec<Option<Node<'_>>> =
        subjects.iter().map(|s| namespace_of(*s)).collect();
    subjects
        .iter()
        .any(|subject| namespace_matches(source, &namespaces, subject))
}

fn namespace_matches<'a>(
    source: &SourceFile,
    namespaces: &[Option<Node<'a>>],
    subject: &Node<'a>,
) -> bool {
    namespaces
        .iter()
        .any(|ns| ns.is_some_and(|ns| ns.id() != subject.id() && same_bytes(source, ns, *subject)))
}

fn same_bytes(source: &SourceFile, a: Node<'_>, b: Node<'_>) -> bool {
    node_bytes(source, a) == node_bytes(source, b)
}

/// Flatten the `&&` chain into its non-`and` leaf operands.
fn collect_leaves<'a>(node: Node<'a>, leaves: &mut Vec<Node<'a>>) {
    if node.kind() == "binary" {
        if let (Some(l), Some(r)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) {
            collect_leaves(l, leaves);
            collect_leaves(r, leaves);
            return;
        }
    }
    leaves.push(node);
}

fn is_defined_call(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "unary"
        && anon_operator(source, node)
            .as_deref()
            == Some(b"defined?")
}

fn defined_subject<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    let mut operand = node.children(&mut cur).find(|c| c.is_named())?;
    while operand.kind() == "parenthesized_statements" {
        let mut cur = operand.walk();
        operand = operand.children(&mut cur).find(|c| c.is_named())?;
    }
    matches!(
        operand.kind(),
        "constant" | "scope_resolution" | "call" | "command_call"
    )
    .then_some(operand)
}

fn namespace_of(node: Node<'_>) -> Option<Node<'_>> {
    match node.kind() {
        "scope_resolution" => node.child_by_field_name("scope"),
        "call" | "command_call" => node.child_by_field_name("receiver"),
        _ => None,
    }
}

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CombinableDefined, "cops/style/combinable_defined");
}

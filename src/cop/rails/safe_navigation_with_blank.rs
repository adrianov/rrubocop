//! Rails/SafeNavigationWithBlank — avoid `&.blank?` in conditionals.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SafeNavigationWithBlank;

const MSG: &str =
    "Avoid calling `blank?` with the safe navigation operator in conditionals.";

fn is_conditional(kind: &str) -> bool {
    matches!(
        kind,
        "if" | "unless" | "if_modifier" | "unless_modifier" | "elsif"
    )
}

fn named_condition<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("condition").or_else(|| {
        let mut cur = node.walk();
        node.named_children(&mut cur)
            .find(|n| !matches!(n.kind(), "then" | "else" | "elsif" | "end"))
    })
}

fn condition_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "if" | "unless" | "elsif" => named_condition(node),
        "if_modifier" | "unless_modifier" => {
            // body is first; condition is last named (call/identifier/…).
            let mut cur = node.walk();
            node.named_children(&mut cur).last()
        }
        _ => None,
    }
}

fn safe_nav_op<'a>(source: &'a SourceFile, call: Node<'a>) -> Option<Node<'a>> {
    let mut cur = call.walk();
    call.children(&mut cur)
        .find(|c| node_bytes(source, *c) == b"&.")
}

fn blank_safe_nav<'a>(source: &'a SourceFile, cond: Node<'a>) -> Option<Node<'a>> {
    if !matches!(cond.kind(), "call" | "command") {
        return None;
    }
    if call_method_name(source, cond) != Some(b"blank?") {
        return None;
    }
    safe_nav_op(source, cond)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !is_conditional(node.kind()) {
        return None;
    }
    let op = blank_safe_nav(source, condition_of(node)?)?;
    Some(Hit::node(node, MSG.to_string()).edit(op.start_byte(), op.end_byte(), "."))
}

impl Cop for SafeNavigationWithBlank {
    fn name(&self) -> &'static str {
        "Rails/SafeNavigationWithBlank"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless", "if_modifier", "unless_modifier", "elsif"]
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
    crate::cop_fixture_tests!(SafeNavigationWithBlank, "cops/rails/safe_navigation_with_blank");
}

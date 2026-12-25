//! Style/InverseMethods — use the inverse method instead of `!.method`.

mod block_form;
mod tables;

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use tables::emit;

pub struct InverseMethods;

const EQUALITY_METHODS: &[&[u8]] = &[b"==", b"!=", b"=~", b"!~", b"<=", b">=", b"<", b">"];

/// Inner method-call candidate under a `!` unary: the call itself, or one
/// wrapped in parentheses (RuboCop `begin`).
struct MethodCandidate<'a> {
    call: Node<'a>,
    method: &'a [u8],
    args: Vec<Node<'a>>,
    paren: bool,
}

fn method_candidate<'a>(source: &'a SourceFile, operand: Node<'a>) -> Option<MethodCandidate<'a>> {
    if operand.kind() == "call" {
        return call_candidate(source, operand, false);
    }
    if operand.kind() == "parenthesized_statements" {
        return parenthesized_candidate(source, operand);
    }
    None
}

fn call_candidate<'a>(
    source: &'a SourceFile,
    call: Node<'a>,
    paren: bool,
) -> Option<MethodCandidate<'a>> {
    Some(MethodCandidate {
        args: crate::cop::shared::argument_nodes(call),
        method: call_method_name(source, call)?,
        call,
        paren,
    })
}

/// `!(...)`: sole call, or parenthesized binary equality `!(foo == bar)`.
fn parenthesized_candidate<'a>(
    source: &'a SourceFile,
    operand: Node<'a>,
) -> Option<MethodCandidate<'a>> {
    let inner = block_form::sole_statement(operand)?;
    if call_method_name(source, inner).is_some() {
        return call_candidate(source, inner, true);
    }
    if inner.kind() != "binary" {
        return None;
    }
    let op = inner.child_by_field_name("operator")?;
    let method = node_bytes(source, op);
    let args = vec![inner.child_by_field_name("right")?];
    Some(MethodCandidate { args, method, call: inner, paren: true })
}

fn is_bang_unary(node: Node<'_>) -> bool {
    node.kind() == "unary"
        && node
            .children(&mut node.walk())
            .any(|c| !c.is_named() && (c.kind() == "!" || c.kind() == "not"))
}

fn unary_hit<'a>(
    source: &SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(usize, usize, String, Vec<(usize, usize, String)>)> {
    if !is_bang_unary(node) {
        return None;
    }
    let operand = node.child_by_field_name("operand")?;
    let cand = method_candidate(source, operand)?;
    let method = cand.method;
    let inverse = tables::lookup_inverse(config, method)?.to_string();
    if vetoed(source, node, &cand, method, config) {
        return None;
    }
    Some(unary_hit_span(node, &cand, method, inverse))
}

/// Span, message, and correction edits for a confirmed unary hit.
fn unary_hit_span(
    node: Node<'_>,
    cand: &MethodCandidate<'_>,
    method: &[u8],
    inverse: String,
) -> (usize, usize, String, Vec<(usize, usize, String)>) {
    let method_str = String::from_utf8_lossy(method).into_owned();
    let edits = correction_edits(node, cand, method, inverse.clone());
    (node.start_byte(), node.end_byte(), tables::msg(&inverse, &method_str), edits)
}

/// All skip-guards for a unary candidate, in reference order.
fn vetoed(
    source: &SourceFile,
    node: Node<'_>,
    cand: &MethodCandidate,
    method: &[u8],
    config: &CopConfig,
) -> bool {
    if double_negated(node) {
        return true;
    }
    if call_receiver(cand.call).is_some()
        && crate::cop::shared::call_safe_navigation(cand.call)
        && tables::SAFE_NAV_INCOMPATIBLE.contains(&method)
    {
        return true;
    }
    if possible_class_hierarchy_check(source, cand, method) {
        return true;
    }
    block_form::covers_unary(source, node, config)
}

fn double_negated(node: Node<'_>) -> bool {
    node.parent().is_some_and(is_bang_unary)
}

/// When comparing classes, `!(Integer < Numeric)` is not `Integer > Numeric`.
fn possible_class_hierarchy_check(
    source: &SourceFile,
    cand: &MethodCandidate,
    method: &[u8],
) -> bool {
    if !tables::CLASS_COMPARISON_METHODS.contains(&method) {
        return false;
    }
    let lhs = cand
        .call
        .child_by_field_name("receiver")
        .or_else(|| cand.call.child_by_field_name("left"));
    lhs.is_some_and(|l| tables::camel_case_constant(source, l))
        || (cand.args.len() == 1 && tables::camel_case_constant(source, cand.args[0]))
}

fn correction_edits(
    unary: Node<'_>,
    cand: &MethodCandidate,
    method: &[u8],
    inverse: String,
) -> Vec<(usize, usize, String)> {
    let Some(sel) = method_node(cand.call) else {
        return Vec::new();
    };
    let mut edits = vec![
        (unary.start_byte(), cand.call.start_byte(), String::new()),
        (sel.start_byte(), sel.end_byte(), inverse),
    ];
    if cand.paren || EQUALITY_METHODS.contains(&method) {
        edits.push((cand.call.end_byte(), unary.end_byte(), String::new()));
    }
    edits
}

impl Cop for InverseMethods {
    fn name(&self) -> &'static str {
        "Style/InverseMethods"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unary", "block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let hit = match node.kind() {
            "unary" => unary_hit(source, node, config),
            "block" | "do_block" => block_form::block_hit(source, node, config),
            _ => None,
        };
        if let Some((start, end, msg, edits)) = hit {
            emit(self, source, start, end, msg, &edits, diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(InverseMethods, "cops/style/inverse_methods");
}

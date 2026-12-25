//! Rails/CompactBlank — use `compact_blank` instead of blank-filtering blocks.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct CompactBlank;

const DESTRUCTIVE: &[&[u8]] = &[b"delete_if", b"keep_if"];

fn is_bad_predicate(method: &[u8]) -> bool {
    method == b"blank?" || method == b"present?"
}

fn predicate_for_method(method: &[u8], pred: &[u8]) -> bool {
    match pred {
        b"blank?" => matches!(method, b"reject" | b"delete_if"),
        b"present?" => matches!(method, b"select" | b"filter" | b"keep_if"),
        _ => false,
    }
}

/// `&:blank?` / `&:present?` block-pass argument.
fn block_pass_predicate(source: &SourceFile, node: Node<'_>) -> Option<&'static [u8]> {
    argument_nodes(node).iter().find_map(|arg| -> Option<&'static [u8]> {
        if !matches!(arg.kind(), "block_argument" | "block_pass") {
            return None;
        }
        let inner = arg.named_child(0)?;
        let bytes = node_bytes(source, inner);
        if bytes == b":blank?" {
            return Some(b"blank?");
        }
        if bytes == b":present?" {
            return Some(b"present?");
        }
        None
    })
}

/// Attached `block`/`do_block` node, if the call has one.
fn attached_block<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.child_by_field_name("block")
}

fn block_param_names<'a>(source: &'a SourceFile, block: Node<'a>) -> Vec<&'a [u8]> {
    let Some(params) = block.child_by_field_name("parameters") else {
        return Vec::new();
    };
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .filter(|n| n.is_named() && n.kind() != "block_local_variable")
        .map(|n| node_bytes(source, n))
        .collect()
}

/// Block body must be exactly `<lvar>.blank?` / `<lvar>.present?`.
fn block_body_predicate<'a>(
    source: &'a SourceFile,
    block: Node<'a>,
) -> Option<(&'static [u8], &'a [u8])> {
    let body = block.child_by_field_name("body")?;
    let stmt = single_statement(body)?;
    if stmt.kind() != "call" {
        return None;
    }
    let pred = bad_predicate(source, stmt)?;
    let recv = stmt.child_by_field_name("receiver")?;
    if recv.kind() != "identifier" {
        return None;
    }
    Some((pred, node_bytes(source, recv)))
}

/// The block body as a single statement, if it holds exactly one.
fn single_statement<'a>(body: Node<'a>) -> Option<Node<'a>> {
    let stmts: Vec<Node<'_>> = if matches!(body.kind(), "body_statement" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur).collect()
    } else {
        vec![body]
    };
    (stmts.len() == 1).then(|| stmts[0])
}

/// `blank?`/`present?` called without arguments on some receiver.
fn bad_predicate(source: &SourceFile, stmt: Node<'_>) -> Option<&'static [u8]> {
    let pred = call_method_name(source, stmt)?;
    if !is_bad_predicate(pred) || stmt.child_by_field_name("arguments").is_some() {
        return None;
    }
    Some(if pred == b"blank?" { b"blank?" } else { b"present?" })
}

/// Block-pass shorthand `each(&:blank?)` matches without a block.
fn block_pass_matches(source: &SourceFile, node: Node<'_>, method: &[u8]) -> bool {
    block_pass_predicate(source, node).is_some_and(|pred| predicate_for_method(method, pred))
}

fn bad_usage<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Option<Node<'a>>)> {
    let Some(method) = call_method_name(source, node) else {
        return None;
    };
    if block_pass_matches(source, node, method) {
        return Some((node, None));
    }
    let block = attached_block(node)?;
    let Some((pred, recv)) = block_body_predicate(source, block) else {
        return None;
    };
    if !predicate_for_method(method, pred) {
        return None;
    }
    let params = block_param_names(source, block);
    let matches_args =
        (params.len() == 1 && params[0] == recv) || (params.len() == 2 && params[1] == recv);
    matches_args.then_some((node, Some(block)))
}

fn check_send(
    cop: &CompactBlank,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(method) = call_method_name(source, node) else {
        return;
    };
    let Some((_, block)) = bad_usage(source, node) else {
        return;
    };
    let end = block.map(|b| b.end_byte()).unwrap_or(node.end_byte());
    let start = offense_start(node);
    let preferred = preferred_for(method);
    let msg = format!("Use `{preferred}` instead.");
    emit_opt(
        cop,
        source,
        Some(Hit::new(start, end, msg).edit(start, end, preferred)),
        diagnostics,
        corrections,
    );
}

fn offense_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method")
        .map(|m| m.start_byte())
        .unwrap_or_else(|| node.start_byte())
}

fn preferred_for(method: &[u8]) -> &'static str {
    if DESTRUCTIVE.contains(&method) { "compact_blank!" } else { "compact_blank" }
}

impl Cop for CompactBlank {
    fn name(&self) -> &'static str {
        "Rails/CompactBlank"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"reject", b"delete_if", b"select", b"filter", b"keep_if"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_send(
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
    crate::cop_fixture_tests!(CompactBlank, "cops/rails/compact_blank");
}

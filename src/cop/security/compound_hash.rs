//! Security/CompoundHash — delegate to `[...].hash` instead of combining manually.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const COMBINATOR_MSG: &str = "Use `[...].hash` instead of combining hash values manually.";
const MONUPLE_MSG: &str =
    "Delegate hash directly without wrapping in an array when only using a single value.";
const REDUNDANT_MSG: &str = "Calling .hash on elements of a hashed array is redundant.";

const COMBINING_OPS: [&[u8]; 4] = [b"^", b"+", b"*", b"|"];

pub struct CompoundHash;

impl Cop for CompoundHash {
    fn name(&self) -> &'static str {
        "Security/CompoundHash"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "operator_assignment", "call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if combining_op(source, node).is_some()
            && is_outermost_combinator(node)
            && contained_in_hash_method(source, node)
        {
            emit(self, source, node, COMBINATOR_MSG, diagnostics);
            return;
        }
        if matches!(node.kind(), "call" | "command" | "command_call") {
            if is_monuple_hash(source, node) {
                emit(self, source, node, MONUPLE_MSG, diagnostics);
            } else if is_redundant_hash(source, node) {
                emit(self, source, node, REDUNDANT_MSG, diagnostics);
            }
        }
    }
}

fn emit(
    cop: &CompoundHash,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, column) = source.offset_to_line_col(node.start_byte());
    diagnostics.push(cop.diagnostic(source, line, column, msg.to_string()));
}

/// `Some(op_bytes)` for a bad hash combinator (`^ + * |` send / binary, or their
/// op-asgn `^=`… forms); `None` when the node is not combinator-shaped at all.
fn combining_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    match node.kind() {
        "binary" | "operator_assignment" => op_combining_op(source, node),
        "call" | "command" | "command_call" => call_combining_op(source, node),
        _ => None,
    }
}

fn op_combining_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    op_assignment_operator(source, node).filter(|op| COMBINING_OPS.contains(op))
}

fn call_combining_op<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    call_method_name(source, node).filter(|m| {
        COMBINING_OPS.contains(m) && call_receiver(node).is_some()
    })
}

/// Operator bytes of a `binary` / `operator_assignment` node; an
/// `operator_assignment` keeps its `=` suffix.
fn op_assignment_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("operator").map(|op| node_bytes(source, op))
}

/// Only the outermost combinator in `a ^ b ^ c` is reported.
fn is_outermost_combinator(node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(anc) = cur {
        if anc.kind() == "binary" || anc.kind() == "operator_assignment" {
            return false;
        }
        cur = anc.parent();
    }
    true
}

/// Node is inside a `def hash` / `def self.hash` / `define_method(:hash)` (zero args).
fn contained_in_hash_method(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(anc) = cur {
        if is_hash_method_definition(source, &anc) {
            return true;
        }
        cur = anc.parent();
    }
    false
}

fn is_hash_method_definition(source: &SourceFile, node: &Node<'_>) -> bool {
    match node.kind() {
        "method" | "singleton_method" => {
            node.child_by_field_name("name").is_some_and(|n| {
                n.kind() == "identifier" && node_bytes(source, n) == b"hash"
            }) && zero_params(node)
        }
        "block" => is_define_method_hash(source, node),
        _ => false,
    }
}

fn zero_params(node: &Node<'_>) -> bool {
    match node.child_by_field_name("parameters") {
        Some(params) => {
            let mut cur = params.walk();
            params.named_children(&mut cur).next().is_none()
        }
        None => true,
    }
}

fn is_define_method_hash(source: &SourceFile, node: &Node<'_>) -> bool {
    let Some(call) = node.child(0) else {
        return false;
    };
    if !matches!(call.kind(), "call" | "command" | "command_call") {
        return false;
    }
    if !matches!(
        call_method_name(source, call),
        Some(b"define_method") | Some(b"define_singleton_method")
    ) {
        return false;
    }
    crate::cop::shared::argument_nodes(call)
        .first()
        .is_some_and(|arg| {
            arg.kind() == "simple_symbol" && node_bytes(source, *arg) == b":hash"
        })
}

fn is_monuple_hash(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"hash") {
        return false;
    }
    call_receiver(node)
        .is_some_and(|recv| recv.kind() == "array" && recv.named_child_count() == 1)
}

/// `.hash` called on an element of an array that itself is `.hash`-ed:
/// node's parent is the array literal, whose parent is `[...].hash`.
fn is_redundant_hash(source: &SourceFile, node: Node<'_>) -> bool {
    if call_method_name(source, node) != Some(b"hash") {
        return false;
    }
    node.parent()
        .filter(|p| p.kind() == "array")
        .and_then(|array| array.parent())
        .is_some_and(|send| {
            send.kind() == "call" && call_method_name(source, send) == Some(b"hash")
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(CompoundHash, "cops/security/compound_hash");
}

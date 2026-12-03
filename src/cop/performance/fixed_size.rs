//! Performance/FixedSize — no `size` on statically sized literals.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, is_const_assign, named_kids};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, block_of, emit};

pub struct FixedSize;

const LITERALS: &[&str] = &[
    "array",
    "string_array",
    "symbol_array",
    "hash",
    "string",
    "simple_symbol",
    "delimited_symbol",
];

fn dynamic(literal: Node<'_>) -> bool {
    let splat = match literal.kind() {
        "array" => "splat_argument",
        "hash" => "hash_splat_argument",
        "string" | "delimited_symbol" => "interpolation",
        _ => return false,
    };
    named_kids(literal).iter().any(|c| c.kind() == splat)
}

/// The call, or any ancestor, is a block or a constant assignment.
fn allowed_context(node: Node<'_>) -> bool {
    let mut cur = Some(node);
    while let Some(parent) = cur {
        let block = matches!(parent.kind(), "block" | "do_block" | "lambda") || block_of(parent).is_some();
        if block || is_const_assign(parent) {
            return true;
        }
        cur = parent.parent();
    }
    false
}

fn fixed_literal(source: &SourceFile, node: Node<'_>) -> bool {
    let counted = matches!(call_method_name(source, node), Some(b"count" | b"length" | b"size"));
    let Some(recv) = call_receiver(node).filter(|r| LITERALS.contains(&r.kind())) else {
        return false;
    };
    counted && argument_nodes(node).first().is_none_or(|a| a.kind() == "string") && !dynamic(recv)
}

impl Cop for FixedSize {
    fn name(&self) -> &'static str {
        "Performance/FixedSize"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"count", b"length", b"size"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if allowed_context(node) || !fixed_literal(source, node) {
            return;
        }
        emit(
            self,
            source,
            Hit::node(node, "Do not compute the size of statically sized objects.".into()),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FixedSize, "cops/performance/fixed_size");
}

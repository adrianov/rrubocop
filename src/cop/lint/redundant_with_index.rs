//! Lint/RedundantWithIndex — `each_with_index`/`with_index` without an index param.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RedundantWithIndex.
pub struct RedundantWithIndex;

const MSG_EACH_WITH_INDEX: &str = "Use `each` instead of `each_with_index`.";
const MSG_WITH_INDEX: &str = "Remove redundant `with_index`.";

impl Cop for RedundantWithIndex {
    fn name(&self) -> &'static str {
        "Lint/RedundantWithIndex"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"each_with_index", b"with_index"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        let Some(selector) = offense_selector(source, node, method) else {
            return;
        };
        let msg = msg_for(method);
        let (line, col) = source.offset_to_line_col(selector.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg.to_string()));
        apply_correction(source, node, method, corrections, self.name());
    }
}

/// Selector node when the call really is a redundant indexed loop.
fn offense_selector<'a>(
    source: &SourceFile,
    node: Node<'a>,
    method: &[u8],
) -> Option<Node<'a>> {
    let block = block_child(node)?;
    if matches!(method, b"with_index") && call_receiver(node).and_then(call_receiver).is_none() {
        return None;
    }
    if !single_block_param(source, node, Some(block)) {
        return None;
    }
    method_node(node)
}

fn msg_for(method: &[u8]) -> &'static str {
    if method == b"each_with_index" {
        MSG_EACH_WITH_INDEX
    } else {
        MSG_WITH_INDEX
    }
}

fn apply_correction(
    source: &SourceFile,
    node: Node<'_>,
    method: &[u8],
    mut corrections: Option<&mut Vec<Correction>>,
    name: &'static str,
) {
    if corrections.is_none() {
        return;
    }
    let Some(selector) = method_node(node) else {
        return;
    };
    if method == b"each_with_index" {
        push_replace(&mut corrections, selector.start_byte(), selector.end_byte(), "each", name);
    } else if let Some(dot) = dot_token(source, node) {
        push_replace(&mut corrections, dot.start_byte(), selector.end_byte(), "", name);
    }
}

fn block_child(node: Node<'_>) -> Option<Node<'_>> {
    node.children(&mut node.walk())
        .find(|c| c.is_named() && matches!(c.kind(), "block" | "do_block"))
}

/// True when the block takes exactly one argument (`|v|` or implicit `_1`).
fn single_block_param(source: &SourceFile, node: Node<'_>, block: Option<Node<'_>>) -> bool {
    if let Some(block) = block {
        if let Some(params) = block.child_by_field_name("parameters") {
            return named_kids(params).len() == 1;
        }
    }
    implicit_param_used(source, node)
}

fn implicit_param_used(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(block) = block_child(node) else {
        return false;
    };
    let mut found = false;
    let mut stack = vec![block];
    while let Some(current) = stack.pop() {
        if current.kind() == "identifier" && node_bytes(source, current) == b"_1" {
            found = true;
        }
        let mut cur = current.walk();
        for child in current.children(&mut cur) {
            stack.push(child);
        }
    }
    found
}

fn dot_token<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantWithIndex, "cops/lint/redundant_with_index");

    #[test]
    fn no_offense_variants() {
        let src = b"\
ary.each_with_index { |v, i| v }
ary.each.with_index { |v, i| v }
ary.each.with_index(1) { |v, i| v }
ary.map.with_index { |v, i| v }
";
        crate::testutil::assert_cop_no_offenses_full(&RedundantWithIndex, src);
    }
}

//! Lint/RedundantWithObject — `each_with_object`/`with_object` without memo param.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, method_node, named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RedundantWithObject.
pub struct RedundantWithObject;

const MSG_EACH_WITH_OBJECT: &str = "Use `each` instead of `each_with_object`.";
const MSG_WITH_OBJECT: &str = "Remove redundant `with_object`.";

impl Cop for RedundantWithObject {
    fn name(&self) -> &'static str {
        "Lint/RedundantWithObject"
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
        &[b"each_with_object", b"with_object"]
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
        let Some(selector) = offense_selector(source, node) else {
            return;
        };
        let msg = msg_for(method);
        let (line, col) = source.offset_to_line_col(selector.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg.to_string()));
        apply_correction(source, node, selector, method, corrections, self.name());
    }
}

/// Selector node when the call really is a redundant `*_with_object` loop.
fn offense_selector<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let block = block_child(node)?;
    if argument_nodes(node).len() != 1 {
        return None;
    }
    if !single_block_param(source, node, Some(block)) {
        return None;
    }
    method_node(node)
}

fn msg_for(method: &[u8]) -> &'static str {
    if method == b"each_with_object" {
        MSG_EACH_WITH_OBJECT
    } else {
        MSG_WITH_OBJECT
    }
}

fn apply_correction(
    source: &SourceFile,
    node: Node<'_>,
    selector: Node<'_>,
    method: &[u8],
    mut corrections: Option<&mut Vec<Correction>>,
    name: &'static str,
) {
    if corrections.is_none() {
        return;
    }
    let end = args_end(node, selector);
    if method == b"each_with_object" {
        push_replace(&mut corrections, selector.start_byte(), end, "each", name);
    } else if let Some(dot) = dot_token(source, node) {
        push_replace(&mut corrections, dot.start_byte(), end, "", name);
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

fn args_end(node: Node<'_>, selector: Node<'_>) -> usize {
    argument_nodes(node)
        .last()
        .map_or(selector.end_byte(), |a| a.end_byte())
}

fn dot_token<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantWithObject, "cops/lint/redundant_with_object");

    #[test]
    fn no_offense_variants() {
        let src = b"\
ary.each_with_object([]) { |v, o| v }
ary.each.with_object([]) { |v, o| v }
ary.each_with_object({}) { |(k, v), o| v }
ary.each { |v| v }
";
        crate::testutil::assert_cop_no_offenses_full(&RedundantWithObject, src);
    }
}

//! RSpec/IsExpectedSpecify — one-liner `specify { is_expected … }` → `it`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, block_body, call_block, method_span};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct IsExpectedSpecify;

fn is_implicit_name(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "identifier" => {
            let b = node_bytes(source, node);
            b == b"is_expected" || b == b"are_expected"
        }
        "call" | "command" => call_method_name(source, node)
            .is_some_and(|m| m == b"is_expected" || m == b"are_expected"),
        _ => false,
    }
}

fn first_body_stmt(body: Node<'_>) -> Option<Node<'_>> {
    if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .find(|n| n.kind() != "comment")
    } else {
        Some(body)
    }
}

fn implicit_in_body(source: &SourceFile, body: Node<'_>) -> bool {
    let Some(stmt) = first_body_stmt(body) else {
        return false;
    };
    is_implicit_name(source, stmt)
        || call_receiver(stmt).is_some_and(|r| is_implicit_name(source, r))
}

fn brace_specify_body<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let block = call_block(node).filter(|b| b.kind() == "block")?;
    block_body(block)
}

fn report(
    cop: &IsExpectedSpecify,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (start, end) = method_span(node);
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, "Use `it` instead of `specify`.".into());
    if push_replace(corrections, start, end, "it", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for IsExpectedSpecify {
    fn name(&self) -> &'static str {
        "RSpec/IsExpectedSpecify"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"specify"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(body) = brace_specify_body(node) else {
            return;
        };
        if !implicit_in_body(source, body) {
            return;
        }
        report(self, source, node, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IsExpectedSpecify, "cops/rspec/is_expected_specify");
}

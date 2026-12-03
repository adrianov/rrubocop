//! RSpec/IsExpectedSpecify — one-liner `specify { is_expected … }` → `it`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, block_body, call_block};
use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes, push_replace};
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

fn implicit_in_body(source: &SourceFile, body: Node<'_>) -> bool {
    let stmt = if matches!(body.kind(), "body_statement" | "statements" | "block_body") {
        let mut cur = body.walk();
        body.named_children(&mut cur)
            .find(|n| n.kind() != "comment")
    } else {
        Some(body)
    };
    let Some(stmt) = stmt else {
        return false;
    };
    if is_implicit_name(source, stmt) {
        return true;
    }
    call_receiver(stmt).is_some_and(|r| is_implicit_name(source, r))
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
        let Some(block) = call_block(node).filter(|b| b.kind() == "block") else {
            return;
        };
        let Some(body) = block_body(block) else {
            return;
        };
        if !implicit_in_body(source, body) {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let mut diag =
            self.diagnostic(source, line, col, "Use `it` instead of `specify`.".into());
        if push_replace(
            &mut corrections,
            meth.start_byte(),
            meth.end_byte(),
            "it",
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IsExpectedSpecify, "cops/rspec/is_expected_specify");
}

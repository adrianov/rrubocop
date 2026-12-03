//! RSpec/StubbedMock — don't configure responses on message expectations.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StubbedMock;

const RESPONSE: &[&[u8]] = &[
    b"and_return",
    b"and_raise",
    b"and_throw",
    b"and_yield",
    b"and_call_original",
    b"and_wrap_original",
];

fn receive_matcher(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(
        call_method_name(source, node),
        Some(b"receive" | b"receive_message_chain" | b"receive_messages")
    )
}

fn response_configured(source: &SourceFile, mut node: Node<'_>) -> bool {
    if matches!(node.kind(), "do_block" | "block") {
        return node.parent().is_some_and(|p| receive_matcher(source, p));
    }
    if call_method_name(source, node) == Some(b"receive_messages") {
        return true;
    }
    for _ in 0..8 {
        if RESPONSE.contains(&call_method_name(source, node).unwrap_or(b"")) {
            return true;
        }
        if receive_matcher(source, node) {
            return false;
        }
        let Some(recv) = call_receiver(node) else {
            break;
        };
        node = recv;
    }
    false
}

fn stubbed_expect<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !is_runner(call_method_name(source, node).unwrap_or(b"")) {
        return None;
    }
    let expect = call_receiver(node)?;
    if call_method_name(source, expect) != Some(b"expect") {
        return None;
    }
    let matcher = argument_nodes(node).into_iter().next()?;
    response_configured(source, matcher).then_some(expect)
}

impl Cop for StubbedMock {
    fn name(&self) -> &'static str {
        "RSpec/StubbedMock"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"not_to", b"to_not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(expect) = stubbed_expect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(expect.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            "Prefer `allow` over `expect` when configuring a response.".into(),
        );
        diag.highlight_length = expect.end_byte().saturating_sub(expect.start_byte()).max(1);
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StubbedMock, "cops/rspec/stubbed_mock");
}

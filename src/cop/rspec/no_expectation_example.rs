//! RSpec/NoExpectationExample — examples must contain an expectation.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_expectation, is_runner, method_loc,
};
use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NoExpectationExample;
const MSG: &str = "No expectation found in this example.";
const REGULAR: &[&[u8]] = &[b"it", b"specify", b"example", b"fit", b"fspecify", b"fexample", b"focus"];

fn is_expected_runner(source: &SourceFile, n: Node<'_>) -> bool {
    is_runner(call_method_name(source, n).unwrap_or(b""))
        && call_receiver(n).is_some_and(|recv| {
            recv.kind() == "identifier" && node_bytes(source, recv) == b"is_expected"
        })
}

fn bare_expectation(source: &SourceFile, n: Node<'_>) -> bool {
    call_receiver(n).is_none()
        && call_method_name(source, n).is_some_and(|m| {
            is_expectation(m)
                || matches!(m, b"should" | b"should_not")
                || std::str::from_utf8(m).unwrap_or("").starts_with("expect_")
                || std::str::from_utf8(m).unwrap_or("").starts_with("assert_")
        })
}

fn has_expectation(source: &SourceFile, body: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(body, |n| {
        if found || !matches!(n.kind(), "call" | "command") {
            return;
        }
        if bare_expectation(source, n) || is_expected_runner(source, n) {
            found = true;
        }
    });
    found
}

impl Cop for NoExpectationExample {
    fn name(&self) -> &'static str { "RSpec/NoExpectationExample" }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !bare_rspec_call(source, node).is_some_and(|m| REGULAR.contains(&m)) { return; }
        let Some(body) = call_block(node).and_then(block_body) else { return; };
        if has_expectation(source, body) { return; }
        let (line, col) = method_loc(source, node);
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NoExpectationExample, "cops/rspec/no_expectation_example");
}

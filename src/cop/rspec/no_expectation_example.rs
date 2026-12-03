//! RSpec/NoExpectationExample — examples must contain an expectation.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, block_body, call_block, is_expectation,
};
use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NoExpectationExample;
const MSG: &str = "No expectation found in this example.";
const REGULAR: &[&[u8]] = &[b"it", b"specify", b"example", b"fit", b"fspecify", b"fexample", b"focus"];

fn has_expectation(source: &SourceFile, body: Node<'_>) -> bool {
    let mut found = false;
    for_each_descendant(body, |n| {
        if found || !matches!(n.kind(), "call" | "command") || call_receiver(n).is_some() {
            return;
        }
        if call_method_name(source, n).is_some_and(|m| {
            is_expectation(m)
                || std::str::from_utf8(m).unwrap_or("").starts_with("expect_")
                || std::str::from_utf8(m).unwrap_or("").starts_with("assert_")
        }) {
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
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NoExpectationExample, "cops/rspec/no_expectation_example");
}

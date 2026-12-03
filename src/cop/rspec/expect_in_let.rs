//! RSpec/ExpectInLet — no expectations inside `let`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, block_body, call_block, method_loc};
use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExpectInLet;

fn is_expectation(name: &[u8]) -> bool {
    matches!(
        name,
        b"expect" | b"is_expected" | b"expect_any_instance_of" | b"expect_any_instance"
    )
}

fn bare_expectation<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if call_receiver(node).is_some() {
        return None;
    }
    call_method_name(source, node).filter(|n| is_expectation(n))
}

fn report_expectation(
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    cop: &ExpectInLet,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = method_loc(source, node);
    let expect = std::str::from_utf8(name).unwrap_or("expect");
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!("Do not use `{expect}` in let"),
    ));
}

fn let_body_expectations(
    source: &SourceFile,
    body: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    cop: &ExpectInLet,
) {
    for_each_descendant(body, |node| {
        if !matches!(node.kind(), "call" | "command") {
            return;
        }
        let Some(name) = bare_expectation(source, node) else {
            return;
        };
        report_expectation(source, node, name, cop, diagnostics);
    });
}

impl Cop for ExpectInLet {
    fn name(&self) -> &'static str {
        "RSpec/ExpectInLet"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"let", b"let!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(body) = call_block(node).and_then(block_body) else {
            return;
        };
        let_body_expectations(source, body, diagnostics, self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExpectInLet, "cops/rspec/expect_in_let");
}

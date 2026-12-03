//! RSpec/IdenticalEqualityAssertion — same expression on both sides of equality.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, method_loc};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes,
};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct IdenticalEqualityAssertion;

fn eq_arg<'a>(source: &SourceFile, matcher: Node<'a>) -> Option<Node<'a>> {
    let name = call_method_name(source, matcher)?;
    if matches!(name, b"eq" | b"eql") {
        return argument_nodes(matcher).into_iter().next();
    }
    if name == b"be" && call_receiver(matcher).is_none() {
        return argument_nodes(matcher).into_iter().next();
    }
    None
}

fn be_equals_rhs<'a>(source: &SourceFile, matcher: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, matcher) != Some(b"==") {
        return None;
    }
    let recv = call_receiver(matcher)?;
    if call_method_name(source, recv) != Some(b"be") {
        return None;
    }
    argument_nodes(matcher).into_iter().next()
}

fn equality_rhs<'a>(source: &SourceFile, matcher: Node<'a>) -> Option<Node<'a>> {
    eq_arg(source, matcher).or_else(|| be_equals_rhs(source, matcher))
}

fn expect_left<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"to") {
        return None;
    }
    let recv = call_receiver(node)?;
    if call_method_name(source, recv) != Some(b"expect") {
        return None;
    }
    argument_nodes(recv).into_iter().next()
}

fn identical_equality(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(left) = expect_left(source, node) else {
        return false;
    };
    let Some(matcher) = argument_nodes(node).into_iter().next() else {
        return false;
    };
    let Some(right) = equality_rhs(source, matcher) else {
        return false;
    };
    node_bytes(source, left) == node_bytes(source, right)
}

impl Cop for IdenticalEqualityAssertion {
    fn name(&self) -> &'static str {
        "RSpec/IdenticalEqualityAssertion"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !identical_equality(source, node) {
            return;
        }
        let (line, col) = method_loc(source, node);
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            "Identical expressions on both sides of the equality may indicate a flawed test.".into(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        IdenticalEqualityAssertion,
        "cops/rspec/identical_equality_assertion"
    );
}

//! RSpec/Be — don't use bare `be` without an argument.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Be;

const MSG: &str = "Don't use `be` without an argument.";

fn bare_be(node: Node<'_>) -> bool {
    call_receiver(node).is_none() && argument_nodes(node).is_empty()
}

fn is_bare_be_matcher(source: &SourceFile, matcher: Node<'_>) -> bool {
    if matcher.kind() == "identifier" && node_bytes(source, matcher) == b"be" {
        return true;
    }
    call_method_name(source, matcher) == Some(b"be") && bare_be(matcher)
}

fn be_without_args<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if !is_runner(call_method_name(source, node)?) {
        return None;
    }
    let matcher = argument_nodes(node).into_iter().next()?;
    if !is_bare_be_matcher(source, matcher) {
        return None;
    }
    method_node(matcher).or(Some(matcher))
}

impl Cop for Be {
    fn name(&self) -> &'static str {
        "RSpec/Be"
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
        let Some(at) = be_without_args(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(at.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Be, "cops/rspec/be");
}

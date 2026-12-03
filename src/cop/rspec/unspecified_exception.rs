//! RSpec/UnspecifiedException — require exception class for `raise_error`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UnspecifiedException;

const MSG: &str = "Specify the exception being captured";

fn bare_raise_matcher<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let name = node_bytes(source, node);
    (name == b"raise_error" || name == b"raise_exception").then_some(node)
}

fn call_raise_matcher<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let name = call_method_name(source, node)?;
    if name != b"raise_error" && name != b"raise_exception" {
        return None;
    }
    if call_receiver(node).is_some() || !argument_nodes(node).is_empty() {
        return None;
    }
    if node.child_by_field_name("block").is_some() {
        return None;
    }
    Some(node)
}

fn raise_matcher<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        "identifier" => bare_raise_matcher(source, node),
        "call" | "command" => call_raise_matcher(source, node),
        _ => None,
    }
}

impl Cop for UnspecifiedException {
    fn name(&self) -> &'static str {
        "RSpec/UnspecifiedException"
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
        if call_method_name(source, node) != Some(b"to") {
            return;
        }
        let Some(matcher) = argument_nodes(node).into_iter().next() else {
            return;
        };
        let Some(at) = raise_matcher(source, matcher) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(at.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnspecifiedException, "cops/rspec/unspecified_exception");
}
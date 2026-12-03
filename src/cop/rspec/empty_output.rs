//! RSpec/EmptyOutput — don't match empty output string.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner, string_lit_text};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyOutput;

fn empty_str(source: &SourceFile, node: Node<'_>) -> bool {
    matches!(node.kind(), "string" | "raw_string")
        && string_lit_text(source, node).is_some_and(str::is_empty)
}

fn empty_output_matcher(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"output")
        && argument_nodes(node).first().is_some_and(|a| empty_str(source, *a))
}

fn find_output_empty<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = Some(node);
    while let Some(n) = cur {
        if empty_output_matcher(source, n) { return Some(n); }
        cur = call_receiver(n);
    }
    None
}

impl Cop for EmptyOutput {
    fn name(&self) -> &'static str { "RSpec/EmptyOutput" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }
    fn interested_call_names(&self) -> &'static [&'static [u8]] { &[b"to", b"not_to", b"to_not"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(runner) = call_method_name(source, node).filter(|n| is_runner(n)) else { return; };
        let Some(matcher) = argument_nodes(node).into_iter().next() else { return; };
        let Some(output) = find_output_empty(source, matcher) else { return; };
        let preferred = if runner == b"to" { "not_to" } else { "to" };
        let (line, col) = source.offset_to_line_col(output.start_byte());
        let mut diag = self.diagnostic(
            source, line, col,
            format!("Use `{preferred}` instead of matching on an empty output."),
        );
        let runner_meth = method_node(node).unwrap_or(node);
        if push_replace(&mut corrections, runner_meth.start_byte(), runner_meth.end_byte(), preferred, self.name()) {
            push_replace(&mut corrections, output.start_byte(), output.end_byte(), "output", self.name());
            diag.corrected = true;
        }
        diagnostics.push(diag);
        let _ = call_receiver;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyOutput, "cops/rspec/empty_output");
}

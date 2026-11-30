//! RSpec/DescribeMethod — second `describe` arg must be `#instance` or `.class`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, is_top_level_group, string_lit_text,
};
use crate::cop::shared::argument_nodes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DescribeMethod;

const MSG: &str =
    "The second argument to describe should be the method being tested. '#instance' or '.class'.";

impl Cop for DescribeMethod {
    fn name(&self) -> &'static str {
        "RSpec/DescribeMethod"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"describe"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(arg) = bad_method_arg(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(arg.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        diag.highlight_length = arg.end_byte() - arg.start_byte();
        diagnostics.push(diag);
    }
}

fn bad_method_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if bare_rspec_call(source, node) != Some(b"describe") || !is_top_level_group(source, node) {
        return None;
    }
    let second = argument_nodes(node).into_iter().nth(1)?;
    let text = string_lit_text(source, second)?;
    (!text.starts_with('#') && !text.starts_with('.')).then_some(second)
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::cop_fixture_tests!(DescribeMethod, "cops/rspec/describe_method");
}

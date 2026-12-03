//! RSpec/ExampleWithoutDescription — examples need descriptions when required.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, call_block, is_example, string_lit_text,
};
use crate::cop::shared::{argument_nodes, call_method_name, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExampleWithoutDescription;

const MSG_OMIT: &str = "Omit the argument when you want to have auto-generated description.";
const MSG_ADD: &str = "Add a description.";

fn empty_string_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    argument_nodes(node)
        .into_iter()
        .find(|a| string_lit_text(source, *a).is_some_and(str::is_empty))
}

fn multiline_example(node: Node<'_>) -> bool {
    call_block(node).is_some_and(|b| b.kind() == "do_block")
}

fn disallow_empty(style: &str, node: Node<'_>) -> bool {
    style == "disallow" || (style == "single_line_only" && multiline_example(node))
}

fn check_missing_desc(
    cop: &ExampleWithoutDescription,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !argument_nodes(node).is_empty() || !disallow_empty(style, node) {
        return;
    }
    if call_method_name(source, node) == Some(b"specify") && multiline_example(node) {
        return;
    }
    let meth = method_node(node).unwrap_or(node);
    let (line, col) = source.offset_to_line_col(meth.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG_ADD.into()));
}

fn check_empty_string(
    cop: &ExampleWithoutDescription,
    source: &SourceFile,
    desc: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(desc.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG_OMIT.into());
    if push_replace(corrections, desc.start_byte(), desc.end_byte(), "", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for ExampleWithoutDescription {
    fn name(&self) -> &'static str {
        "RSpec/ExampleWithoutDescription"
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

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if bare_rspec_call(source, node).is_none_or(|n| !is_example(n)) {
            return;
        }
        if call_block(node).is_none() {
            return;
        }
        let style = config.get_str("EnforcedStyle", "always_allow");
        if let Some(desc) = empty_string_arg(source, node) {
            check_empty_string(self, source, desc, diagnostics, &mut corrections);
            return;
        }
        check_missing_desc(self, source, node, style, diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ExampleWithoutDescription,
        "cops/rspec/example_without_description"
    );
}
//! RSpec/EmptyLineAfterExampleGroup — blank line after nested groups.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, call_block, has_blank_or_end_after, is_group, last_sibling,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyLineAfterExampleGroup;

fn group_name<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let call = block.parent()?;
    if call_block(call) != Some(block) {
        return None;
    }
    bare_rspec_call(source, call)
        .or_else(|| call_method_name(source, call))
        .filter(|m| is_group(m))
}

impl Cop for EmptyLineAfterExampleGroup {
    fn name(&self) -> &'static str {
        "RSpec/EmptyLineAfterExampleGroup"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(name) = group_name(source, node) else {
            return;
        };
        let call = node.parent().unwrap_or(node);
        // RuboCop skips the last group in a begin (incl. sole top-level describe).
        if last_sibling(call) || has_blank_or_end_after(source, node) {
            return;
        }
        report_blank(self, source, call, node, name, diagnostics, &mut corrections);
    }
}

fn report_blank(
    cop: &EmptyLineAfterExampleGroup,
    source: &SourceFile,
    call: Node<'_>,
    block: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let group = std::str::from_utf8(name).unwrap_or("describe");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Add an empty line after `{group}`."),
    );
    if push_replace(corrections, block.end_byte(), block.end_byte(), "\n", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterExampleGroup, "cops/rspec/empty_line_after_example_group");
}

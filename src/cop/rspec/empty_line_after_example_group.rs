//! RSpec/EmptyLineAfterExampleGroup — blank line after nested groups.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, call_block, has_blank_or_end_after, is_group,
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
        if has_blank_or_end_after(source, node) {
            return;
        }
        let call = node.parent().unwrap_or(node);
        let insert_at = node.end_byte();
        let (line, col) = source.offset_to_line_col(call.start_byte());
        let group = std::str::from_utf8(name).unwrap_or("describe");
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Add an empty line after `{group}`."),
        );
        if push_replace(&mut corrections, insert_at, insert_at, "\n", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterExampleGroup, "cops/rspec/empty_line_after_example_group");
}

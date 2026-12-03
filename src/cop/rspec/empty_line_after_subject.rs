//! RSpec/EmptyLineAfterSubject — blank line after `subject`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, call_block, has_blank_or_end_after, inside_spec_group,
    is_subject_helper,
};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyLineAfterSubject;

fn subject_name<'a>(source: &'a SourceFile, block: Node<'_>) -> Option<&'a [u8]> {
    let call = block.parent()?;
    if call_block(call) != Some(block) {
        return None;
    }
    bare_rspec_call(source, call)
        .or_else(|| call_method_name(source, call))
        .filter(|m| is_subject_helper(m))
}

fn report(
    cop: &EmptyLineAfterSubject,
    source: &SourceFile,
    node: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let call = node.parent().unwrap_or(node);
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let subject = std::str::from_utf8(name).unwrap_or("subject");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Add an empty line after `{subject}`."),
    );
    if push_replace(corrections, node.end_byte(), node.end_byte(), "\n", cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for EmptyLineAfterSubject {
    fn name(&self) -> &'static str {
        "RSpec/EmptyLineAfterSubject"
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
        let Some(name) = subject_name(source, node) else {
            return;
        };
        let call = node.parent().unwrap_or(node);
        if !inside_spec_group(source, call) || has_blank_or_end_after(source, node) {
            return;
        }
        report(self, source, node, name, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyLineAfterSubject, "cops/rspec/empty_line_after_subject");
}

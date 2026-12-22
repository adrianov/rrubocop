//! RSpecRails/AvoidSetupHook — use `before` instead of Rails `setup`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, call_block};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AvoidSetupHook;

const MSG: &str = "Use `before` instead of `setup`.";

fn report(
    cop: &AvoidSetupHook,
    source: &SourceFile,
    call: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let meth = method_node(call).unwrap_or(call);
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.into());
    if push_replace(
        corrections,
        meth.start_byte(),
        meth.end_byte(),
        "before",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn setup_block<'a>(source: &SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let call = block.parent()?;
    if call_block(call).is_none() {
        return None;
    }
    if call_receiver(call).is_some() || call_method_name(source, call) != Some(b"setup") {
        return None;
    }
    argument_nodes(call).is_empty().then_some(call)
}

impl Cop for AvoidSetupHook {
    fn name(&self) -> &'static str {
        "RSpecRails/AvoidSetupHook"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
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
        let Some(call) = setup_block(source, node) else {
            return;
        };
        report(self, source, call, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AvoidSetupHook, "cops/rspec_rails/avoid_setup_hook");
}

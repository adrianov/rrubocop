//! RSpec/BeEmpty — prefer `be_empty` over empty array matchers.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, is_runner};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BeEmpty;

const MSG: &str = "Use `be_empty` matchers for checking an empty array.";

fn empty_array_matcher(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    if call_receiver(node).is_some() {
        return false;
    }
    match method {
        b"contain_exactly" => argument_nodes(node).is_empty(),
        b"match_array" => argument_nodes(node)
            .first()
            .is_some_and(|a| a.kind() == "array" && a.named_child_count() == 0),
        _ => false,
    }
}

impl Cop for BeEmpty {
    fn name(&self) -> &'static str {
        "RSpec/BeEmpty"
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

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to", b"not_to", b"to_not"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !is_runner(call_method_name(source, node).unwrap_or(b"")) {
            return;
        }
        let Some(recv) = call_receiver(node) else {
            return;
        };
        if call_method_name(source, recv) != Some(b"expect") {
            return;
        }
        let Some(matcher) = argument_nodes(node).into_iter().next() else {
            return;
        };
        if !empty_array_matcher(source, matcher) {
            return;
        }
        let (line, col) = source.offset_to_line_col(matcher.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(
            &mut corrections,
            matcher.start_byte(),
            matcher.end_byte(),
            "be_empty",
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BeEmpty, "cops/rspec/be_empty");
}

//! RSpec/ContextMethod — use `describe` for method names.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, method_span, string_lit_text};
use crate::cop::shared::{argument_nodes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ContextMethod;

const MSG: &str = "Use `describe` for testing methods.";

fn method_desc(source: &SourceFile, node: Node<'_>) -> bool {
    string_lit_text(source, node).is_some_and(|t| t.starts_with('.') || t.starts_with('#'))
}

fn context_method_target(source: &SourceFile, node: Node<'_>) -> bool {
    bare_rspec_call(source, node) == Some(b"context")
        && argument_nodes(node)
            .into_iter()
            .next()
            .is_some_and(|first| method_desc(source, first))
}

impl Cop for ContextMethod {
    fn name(&self) -> &'static str {
        "RSpec/ContextMethod"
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
        &[b"context"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !context_method_target(source, node) {
            return;
        }
        let (start, end) = method_span(node);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        if push_replace(&mut corrections, start, end, "describe", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ContextMethod, "cops/rspec/context_method");
}

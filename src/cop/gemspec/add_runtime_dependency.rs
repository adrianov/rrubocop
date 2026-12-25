//! Gemspec/AddRuntimeDependency — prefer `add_dependency` over the
//! soft-deprecated `add_runtime_dependency`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_receiver, method_node, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const MSG: &str = "Use `add_dependency` instead of `add_runtime_dependency`.";

pub struct AddRuntimeDependency;

impl Cop for AddRuntimeDependency {
    fn name(&self) -> &'static str {
        "Gemspec/AddRuntimeDependency"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*.gemspec"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"add_runtime_dependency"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        // Mirrors `return if !node.receiver || node.arguments.empty?`.
        if call_receiver(node).is_none() || argument_nodes(node).is_empty() {
            return;
        }
        let Some(sel) = method_node(node) else {
            return;
        };
        push_add_dependency_offense(self, source, node, sel, &mut corrections, diagnostics);
    }
}

fn push_add_dependency_offense(
    cop: &AddRuntimeDependency,
    source: &SourceFile,
    _node: Node<'_>,
    sel: Node<'_>,
    corrections: &mut Option<&mut Vec<crate::correction::Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(sel.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node_bytes(source, sel).iter().filter(|&&b| b != b'\n').count();
    diag.corrected = push_replace(
        corrections,
        sel.start_byte(),
        sel.end_byte(),
        "add_dependency",
        cop.name(),
    );
    diag.correctable = true;
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AddRuntimeDependency, "cops/gemspec/add_runtime_dependency");
}

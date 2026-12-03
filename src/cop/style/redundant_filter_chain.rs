//! Style/RedundantFilterChain — `select.any?` → `any?`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::offense;

pub struct RedundantFilterChain;

impl Cop for RedundantFilterChain {
    fn name(&self) -> &'static str {
        "Style/RedundantFilterChain"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"any?", b"empty?", b"none?", b"one?", b"many?", b"present?",
        ]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = offense(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(hit.sel_start);
        let mut diag = self.diagnostic(source, line, col, hit.msg);
        if push_replace(
            &mut corrections,
            hit.sel_start,
            hit.sel_end,
            hit.prefer,
            self.name(),
        ) | push_replace(
            &mut corrections,
            hit.remove_start,
            hit.remove_end,
            "",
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
    crate::cop_fixture_tests!(RedundantFilterChain, "cops/style/redundant_filter_chain");
}

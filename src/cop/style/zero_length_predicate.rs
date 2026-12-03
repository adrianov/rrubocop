//! Style/ZeroLengthPredicate — `length == 0` → `empty?`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::detect;

pub struct ZeroLengthPredicate;

impl Cop for ZeroLengthPredicate {
    fn name(&self) -> &'static str {
        "Style/ZeroLengthPredicate"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary", "call", "command", "command_call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = detect(source, node) else {
            return;
        };
        let msg = if hit.zero {
            format!("Use `empty?` instead of `{}`.", hit.current)
        } else {
            format!("Use `!empty?` instead of `{}`.", hit.current)
        };
        let (line, col) = source.offset_to_line_col(hit.start);
        let mut diag = self.diagnostic(source, line, col, msg);
        if push_replace(
            &mut corrections,
            hit.start,
            hit.end,
            hit.replacement,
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
    crate::cop_fixture_tests!(ZeroLengthPredicate, "cops/style/zero_length_predicate");
}

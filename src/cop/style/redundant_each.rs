//! Style/RedundantEach — drop chained redundant `each`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::detect;

pub struct RedundantEach;

impl Cop for RedundantEach {
    fn name(&self) -> &'static str {
        "Style/RedundantEach"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"each", b"each_with_index", b"each_with_object"]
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
        let (line, col) = source.offset_to_line_col(hit.start);
        let mut diag = self.diagnostic(source, line, col, hit.msg.to_string());
        if let Some(rep) = hit.replacement {
            if push_replace(&mut corrections, hit.start, hit.end, rep, self.name()) {
                diag.corrected = true;
            }
        } else if let Some((s, e)) = detect::remove_dot_each(source, node) {
            if push_replace(&mut corrections, s, e, "", self.name()) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantEach, "cops/style/redundant_each");
}

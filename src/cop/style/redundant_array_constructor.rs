//! Style/RedundantArrayConstructor — drop redundant `Array(...)` / `Array.new([...])`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::detect;

pub struct RedundantArrayConstructor;

const MSG: &str = "Remove the redundant `Array` constructor.";

impl Cop for RedundantArrayConstructor {
    fn name(&self) -> &'static str {
        "Style/RedundantArrayConstructor"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call", "element_reference"]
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
        let (line, col) = source.offset_to_line_col(hit.offense_start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if push_replace(
            &mut corrections,
            hit.replace_start,
            hit.replace_end,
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
    crate::cop_fixture_tests!(RedundantArrayConstructor, "cops/style/redundant_array_constructor");
}

//! Style/EachWithObject — `inject` / `reduce` → `each_with_object`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::offense;

pub struct EachWithObject;

impl Cop for EachWithObject {
    fn name(&self) -> &'static str {
        "Style/EachWithObject"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        block: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((sel_start, sel_end, method)) = offense(source, block) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(sel_start);
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Use `each_with_object` instead of `{method}`."),
        );
        if push_replace(
            &mut corrections,
            sel_start,
            sel_end,
            "each_with_object",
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
    crate::cop_fixture_tests!(EachWithObject, "cops/style/each_with_object");
}

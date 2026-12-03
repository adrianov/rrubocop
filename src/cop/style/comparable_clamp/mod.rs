//! Style/ComparableClamp — prefer `Comparable#clamp`.

mod array_form;
mod cmp_side;
mod if_form;
mod parts;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ComparableClamp;

const MSG_MIN_MAX: &str = "Use `Comparable#clamp` instead.";

impl Cop for ComparableClamp {
    fn name(&self) -> &'static str {
        "Style/ComparableClamp"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"min", b"max"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        match node.kind() {
            "if" => report_if(self, source, node, diagnostics, &mut corrections),
            _ if array_form::min_max_nested(source, node) => {
                let (line, col) = source.offset_to_line_col(node.start_byte());
                diagnostics.push(self.diagnostic(source, line, col, MSG_MIN_MAX.to_string()));
            }
            _ => {}
        }
    }
}

fn report_if(
    cop: &ComparableClamp,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(prefer) = if_form::clamp_replacement(source, node) else {
        return;
    };
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, format!("Use `{prefer}` instead of `if/elsif/else`."));
    if push_replace(corrections, node.start_byte(), node.end_byte(), prefer, cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ComparableClamp, "cops/style/comparable_clamp");
}
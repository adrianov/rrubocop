//! Style/EmptyBlockParameter — omit pipes for empty block parameters.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/empty_block_parameter.rb

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct EmptyBlockParameter;

const MSG: &str = "Omit pipes for the empty block parameters.";

/// Offense at the `||` block_parameters node when it has no named children.
fn empty_params(node: Node<'_>) -> bool {
    node.kind() == "block_parameters" && node.named_child_count() == 0
}

impl Cop for EmptyBlockParameter {
    fn name(&self) -> &'static str {
        "Style/EmptyBlockParameter"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block_parameters"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // Skip lambda literals (`->() { }`): parameters live under a `lambda` node.
        if node.parent().is_some_and(|p| p.kind() == "lambda") || !empty_params(node) {
            return;
        }
        report(self, source, node, corrections, diagnostics);
    }
}

/// Diagnostic + `||` removal for a flagged empty block-parameters node.
fn report(
    cop: &EmptyBlockParameter,
    source: &SourceFile,
    node: Node<'_>,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let start = node.start_byte();
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node.end_byte() - start;
    if let Some(corr) = corrections {
        if push_pipes_removal(node, corr, cop.name()) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

/// Remove from the block's open brace/keyword to the end of `||`.
fn push_pipes_removal(node: Node<'_>, corr: &mut Vec<Correction>, cop_name: &'static str) -> bool {
    let Some(block) = node.parent() else {
        return false;
    };
    let Some(open) = block
        .children(&mut block.walk())
        .find(|c| !c.is_named() && (c.kind() == "{" || c.kind() == "do"))
    else {
        return false;
    };
    corr.push(Correction {
        start: open.end_byte(),
        end: node.end_byte(),
        replacement: String::new(),
        cop_name,
        cop_index: 0,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EmptyBlockParameter, "cops/style/empty_block_parameter");
}

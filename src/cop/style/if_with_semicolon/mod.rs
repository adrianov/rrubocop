//! Style/IfWithSemicolon — `if cond; body` → ternary / newline / if-else.

mod branches;
mod rewrite;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use branches::{condition_text, keyword, message, require_newline, semicolon_offset};
use rewrite::ternary_replacement;

pub struct IfWithSemicolon;

impl Cop for IfWithSemicolon {
    fn name(&self) -> &'static str {
        "Style/IfWithSemicolon"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if", "unless"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if nested_if(node) {
            return;
        }
        let Some(semi) = semicolon_offset(source, node) else {
            return;
        };
        let msg = message(node, keyword(node), &condition_text(source, node));
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        if apply_fix(self, source, node, semi, &mut corrections) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn nested_if(node: Node<'_>) -> bool {
    node.parent()
        .is_some_and(|p| matches!(p.kind(), "if" | "unless"))
}

fn apply_fix(
    cop: &IfWithSemicolon,
    source: &SourceFile,
    node: Node<'_>,
    semi: usize,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    if require_newline(node) {
        return push_replace(corrections, semi, semi + 1, "\n", cop.name());
    }
    let Some(repl) = ternary_replacement(source, node) else {
        return false;
    };
    push_replace(
        corrections,
        node.start_byte(),
        node.end_byte(),
        repl,
        cop.name(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IfWithSemicolon, "cops/style/if_with_semicolon");
}

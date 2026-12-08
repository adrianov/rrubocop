//! Style/RedundantParentheses — drop needless grouping parens.
//! Covers default RuboCop cases; skips exotic pin/pattern/reparse edges.

mod classify;
mod ignore;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantParentheses;

impl Cop for RedundantParentheses {
    fn name(&self) -> &'static str {
        "Style/RedundantParentheses"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["parenthesized_statements"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(msg) = offense_message(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Don't use parentheses around {msg}."),
        ));
    }
}

fn offense_message(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let kids = crate::cop::shared::named_kids(node);
    if kids.len() != 1 || ignore::syntax(source, node) {
        return None;
    }
    classify::message(node, kids[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantParentheses, "cops/style/redundant_parentheses");
}

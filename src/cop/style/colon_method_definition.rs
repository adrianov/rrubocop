//! Style/ColonMethodDefinition — `def self::bar` must use `.` instead of `::`.

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ColonMethodDefinition;

impl Cop for ColonMethodDefinition {
    fn name(&self) -> &'static str {
        "Style/ColonMethodDefinition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut cursor = node.walk();
        let op = node
            .children(&mut cursor)
            .find(|ch| !ch.is_named() && ch.kind() == "::");
        let Some(op) = op else {
            return;
        };
        let (line, col) = source.offset_to_line_col(op.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            "Do not use `::` for defining class methods.".to_string(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ColonMethodDefinition, "cops/style/colon_method_definition");
}

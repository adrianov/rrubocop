//! Style/ReturnNil — consistent `return` vs `return nil`.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ReturnNil;

fn returns_nil(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    let named: Vec<_> = node.named_children(&mut cur).collect();
    named.len() == 1 && node_bytes(source, named[0]) == b"nil"
}

fn bare_return(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).next().is_none()
}

fn style_fix(source: &SourceFile, node: Node<'_>, style: &str) -> Option<(&'static str, &'static str)> {
    if style == "return" && returns_nil(source, node) {
        Some(("Use `return` instead of `return nil`.", "return"))
    } else if style == "return_nil" && bare_return(node) {
        Some(("Use `return nil` instead of `return`.", "return nil"))
    } else {
        None
    }
}

impl Cop for ReturnNil {
    fn name(&self) -> &'static str {
        "Style/ReturnNil"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["return"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((msg, replacement)) =
            style_fix(source, node, config.get_str("EnforcedStyle", "return"))
        else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg.to_string());
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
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
    crate::cop_fixture_tests!(ReturnNil, "cops/style/return_nil");
}

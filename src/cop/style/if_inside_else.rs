//! Style/IfInsideElse — nest `if` in `else` → `elsif`.

use tree_sitter::Node;

use crate::cop::shared::child_kind;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&crate::parse::source::SourceFile, tree_sitter::Node<'_>, &crate::cop::CopConfig) -> bool =
    crate::cop::style::heuristics::matches_if_inside_else;

pub struct IfInsideElse;

const MSG: &str = "Convert `if` nested inside `else` to `elsif`.";

impl Cop for IfInsideElse {
    fn name(&self) -> &'static str {
        "Style/IfInsideElse"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["if"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(inner) = nested_if_in_else(node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(
            keyword_if(source, inner).unwrap_or(inner).start_byte(),
        );
        diagnostics.push(self.diagnostic(source, line, col, MSG.to_string()));
    }
}

fn nested_if_in_else<'a>(node: Node<'a>, config: &CopConfig) -> Option<Node<'a>> {
    let else_n = child_kind(node, "else")?;
    let inner = else_body(else_n)?;
    if inner.kind() == "if" {
        return Some(inner);
    }
    if inner.kind() == "if_modifier" && !config.get_bool("AllowIfModifier", false) {
        return Some(inner);
    }
    None
}

fn else_body(else_n: Node<'_>) -> Option<Node<'_>> {
    let mut cur = else_n.walk();
    else_n
        .named_children(&mut cur)
        .find(|c| c.kind() != "else")
}

fn keyword_if<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur).find(|c| {
        !c.is_named() && matches!(c.kind(), "if" | "unless")
            || source.as_bytes().get(c.start_byte()..c.end_byte()) == Some(b"if")
            || source.as_bytes().get(c.start_byte()..c.end_byte()) == Some(b"unless")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IfInsideElse, "cops/style/if_inside_else");
}

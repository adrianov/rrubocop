//! Style/IfInsideElse — nest `if` in `else` → `elsif`.

use tree_sitter::Node;

use crate::cop::shared::child_kind;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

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
    // RuboCop only rewrites when `else` contains a single if / if-modifier.
    let inner = sole_else_stmt(else_n)?;
    if inner.kind() == "if" {
        return Some(inner);
    }
    if inner.kind() == "if_modifier" && !config.get_bool("AllowIfModifier", false) {
        return Some(inner);
    }
    None
}

fn sole_else_stmt(else_n: Node<'_>) -> Option<Node<'_>> {
    let mut cur = else_n.walk();
    let kids: Vec<_> = else_n
        .named_children(&mut cur)
        .filter(|c| c.kind() != "else")
        .collect();
    let only = (kids.len() == 1).then_some(kids[0])?;
    if matches!(only.kind(), "begin" | "body_statement") {
        let inner = crate::cop::shared::named_kids(only);
        (inner.len() == 1).then_some(inner[0])
    } else {
        Some(only)
    }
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

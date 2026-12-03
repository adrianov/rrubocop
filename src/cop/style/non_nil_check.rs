//! Style/NonNilCheck — prefer `!x.nil?` over `x != nil`.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NonNilCheck;

fn last_stmt(body: Node<'_>) -> Option<Node<'_>> {
    match body.kind() {
        "begin" | "body_statement" | "block_body" => {
            let mut cur = body.walk();
            body.named_children(&mut cur).last()
        }
        _ => Some(body),
    }
}

fn predicate_final(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node;
    while let Some(parent) = cur.parent() {
        if matches!(parent.kind(), "method" | "singleton_method") {
            let Some(name) = parent.child_by_field_name("name") else {
                return false;
            };
            if !node_bytes(source, name).ends_with(b"?") {
                return false;
            }
            let Some(body) = parent.child_by_field_name("body") else {
                return false;
            };
            return last_stmt(body).is_some_and(|last| last.id() == node.id());
        }
        if matches!(
            parent.kind(),
            "class" | "module" | "program" | "singleton_class"
        ) {
            return false;
        }
        cur = parent;
    }
    false
}

fn not_equal_nil<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "binary" {
        return None;
    }
    let mut cur = node.walk();
    let op = node
        .children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c))?;
    if op != b"!=" {
        return None;
    }
    let right = node.child_by_field_name("right")?;
    if node_bytes(source, right) != b"nil" {
        return None;
    }
    Some(node.child_by_field_name("left")?)
}

impl Cop for NonNilCheck {
    fn name(&self) -> &'static str {
        "Style/NonNilCheck"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(recv) = not_equal_nil(source, node) else {
            return;
        };
        if predicate_final(source, node) {
            return;
        }
        let prefer = format!("!{}.nil?", node_text(source, recv));
        let current = node_text(source, node);
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Prefer `{prefer}` over `{current}`."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NonNilCheck, "cops/style/non_nil_check");
}

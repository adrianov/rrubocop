//! Rails/ArelStar — use `Arel.star` instead of `"*"` on arel_table / const.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ArelStar;

const MSG: &str = "Use `Arel.star` instead of `\"*\"` for expanded column lists.";

fn string_star<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    let content = node
        .named_children(&mut cur)
        .find(|n| n.kind() == "string_content")?;
    (node_bytes(source, content) == b"*").then_some(node)
}

fn is_arel_table_recv(source: &SourceFile, obj: Node<'_>) -> bool {
    // RuboCop: `{const (send _ :arel_table)}` — bare `arel_table` is an identifier
    // in tree-sitter (a nil-receiver send in parser gem).
    matches!(obj.kind(), "constant" | "scope_resolution")
        || (obj.kind() == "identifier" && node_bytes(source, obj) == b"arel_table")
        || (matches!(obj.kind(), "call" | "command")
            && call_method_name(source, obj) == Some(b"arel_table"))
}

fn star_bracket<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if node.kind() != "element_reference" {
        return None;
    }
    let obj = node.named_child(0)?;
    let key = node.named_child(1)?;
    let star = string_star(source, key)?;
    is_arel_table_recv(source, obj).then_some(star)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let star = star_bracket(source, node)?;
    Some(Hit::node(star, MSG.to_string()).edit(star.start_byte(), star.end_byte(), "Arel.star"))
}

impl Cop for ArelStar {
    fn name(&self) -> &'static str {
        "Rails/ArelStar"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ArelStar, "cops/rails/arel_star");
}

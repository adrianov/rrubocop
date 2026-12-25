//! Style/AmbiguousEndlessMethodDefinition — endless methods inside
//! lower-precedence operations (`if`/`unless`/`while`/`until` modifiers, `and`/`or`).

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AmbiguousEndlessMethodDefinition;

impl Cop for AmbiguousEndlessMethodDefinition {
    fn name(&self) -> &'static str {
        "Style/AmbiguousEndlessMethodDefinition"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_endless_method(source, node) {
            return;
        }
        let Some(parent) = node.parent() else {
            return;
        };
        let Some((keyword, position)) = operation_keyword(source, node, parent) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(position);
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Avoid using `{keyword}` statements with endless methods."),
        ));
    }
}

fn is_endless_method(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "method" {
        return false;
    }
    // A regular `def` closes with an `end` token; endless defs have no `end`.
    let mut cur = node.walk();
    !node
        .children(&mut cur)
        .any(|c| !c.is_named() && node_bytes(source, c) == b"end")
}

/// Returns `(keyword, offense byte offset)` for the ambiguous enclosing
/// operation, mirroring the reference matcher:
/// - `if`/`unless` modifier wrapping the endless def,
/// - `and` / `or` with the def as a direct operand,
/// - `while` / `until` modifier whose body is the def.
fn operation_keyword(
    source: &SourceFile,
    def: Node<'_>,
    parent: Node<'_>,
) -> Option<(&'static str, usize)> {
    match parent.kind() {
        "if_modifier" | "unless_modifier" => modifier_arm(source, parent, def),
        "binary" => binary_arm(source, parent, def),
        "while_modifier" | "until_modifier" => {
            let keyword = if parent.kind() == "while_modifier" {
                "while"
            } else {
                "until"
            };
            body_is_def(parent, def).map(|()| (keyword, keyword_offset(parent)))
        }
        _ => None,
    }
}

/// `if` / `unless` modifier wrapping the endless def.
fn modifier_arm(
    source: &SourceFile,
    parent: Node<'_>,
    def: Node<'_>,
) -> Option<(&'static str, usize)> {
    let keyword = match anon_text(source, parent)?.as_str() {
        "if" => "if",
        "unless" => "unless",
        _ => return None,
    };
    body_is_def(parent, def).map(|()| (keyword, keyword_offset(parent)))
}

/// `and` / `or` with the def as a direct operand.
fn binary_arm(
    source: &SourceFile,
    parent: Node<'_>,
    def: Node<'_>,
) -> Option<(&'static str, usize)> {
    let keyword = match anon_operator(source, parent)?.as_slice() {
        b"and" => "and",
        b"or" => "or",
        _ => return None,
    };
    let def_is_operand = matches!(
        parent.child_by_field_name("left"),
        Some(l) if l.id() == def.id()
    ) || matches!(
        parent.child_by_field_name("right"),
        Some(r) if r.id() == def.id()
    );
    def_is_operand.then_some((keyword, keyword_offset(parent)))
}

fn body_is_def(parent: Node<'_>, def: Node<'_>) -> Option<()> {
    (parent.child_by_field_name("body")?.id() == def.id()).then_some(())
}

fn keyword_offset(node: Node<'_>) -> usize {
    node.start_byte()
}

fn anon_operator(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
}

fn anon_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    anon_operator(source, node)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        AmbiguousEndlessMethodDefinition,
        "cops/style/ambiguous_endless_method_definition"
    );
}

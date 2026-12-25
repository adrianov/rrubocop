//! Rails/NegateInclude — `collection.exclude?(obj)` over `!collection.include?(obj)`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct NegateInclude;

const MSG: &str = "Use `.exclude?` and remove the negation part.";

/// `!x.include?(obj)` — a `!` unary over a receiver-carrying `include?` call.
fn negated_include_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let operator = node.child_by_field_name("operator")?;
    if node_bytes(source, operator) != b"!" {
        return None;
    }
    let operand = node.child_by_field_name("operand")?;
    if call_method_name(source, operand) != Some(b"include?") {
        return None;
    }
    let receiver = call_receiver(operand)?;
    let args = argument_nodes(operand);
    if args.len() != 1 {
        return None;
    }
    Some((receiver, args[0]))
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let (receiver, obj) = negated_include_call(source, node)?;
    let replacement = format!(
        "{}.exclude?({})",
        node_text(source, receiver),
        node_text(source, obj),
    );
    Some(
        Hit::node(node, MSG.to_string())
            .edit(node.start_byte(), node.end_byte(), replacement),
    )
}

impl Cop for NegateInclude {
    fn name(&self) -> &'static str {
        "Rails/NegateInclude"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["unary"]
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
    crate::cop_fixture_tests!(NegateInclude, "cops/rails/negate_include");
}

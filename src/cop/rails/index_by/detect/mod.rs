//! Rails/IndexBy — prefer `index_by` over each_with_object/map.to_h patterns.

mod assign;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use assign::{assignment_body, block_params, empty_hash_arg, first_assign};
use replace::index_by_line;

pub struct IndexBy;

const MSG: &str = "Prefer `index_by` over `each_with_object`.";

fn each_with_object_send<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let send = node.parent().filter(|p| matches!(p.kind(), "call" | "command"))?;
    (call_method_name(source, send) == Some(b"each_with_object") && empty_hash_arg(send))
        .then_some(send)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let send = each_with_object_send(source, node)?;
    let (el, memo) = block_params(source, node)?;
    let key = assignment_body(source, first_assign(node)?, el, memo)?;
    Some(
        Hit::node(send, MSG.to_string()).edit(
            send.start_byte(),
            send.end_byte(),
            index_by_line(source, send, node, el, key),
        ),
    )
}

impl Cop for IndexBy {
    fn name(&self) -> &'static str {
        "Rails/IndexBy"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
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
    crate::cop_fixture_tests!(IndexBy, "cops/rails/index_by");
}

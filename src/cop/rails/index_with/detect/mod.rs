//! Rails/IndexWith — prefer `index_with` over each_with_object patterns.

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
use replace::index_with_line;

pub struct IndexWith;

const MSG: &str = "Prefer `index_with` over `each_with_object`.";

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 6.0) >= 6.0
}

fn each_with_object_send<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let send = node.parent().filter(|p| matches!(p.kind(), "call" | "command"))?;
    (call_method_name(source, send) == Some(b"each_with_object") && empty_hash_arg(send))
        .then_some(send)
}

fn index_with_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], Node<'a>)> {
    let send = each_with_object_send(source, node)?;
    let (el, memo) = block_params(source, node)?;
    let val = assignment_body(source, first_assign(node)?, el, memo)?;
    Some((send, el, val))
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if !rails_ok(config) {
        return None;
    }
    let (send, el, val) = index_with_parts(source, node)?;
    Some(
        Hit::node(send, MSG.to_string()).edit(
            send.start_byte(),
            send.end_byte(),
            index_with_line(source, send, el, val),
        ),
    )
}

impl Cop for IndexWith {
    fn name(&self) -> &'static str {
        "Rails/IndexWith"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(IndexWith, "cops/rails/index_with");
}

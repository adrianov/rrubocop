//! Rails/RedundantReceiverInWithOptions — drop block arg receiver in `with_options`.

mod body;
mod fix;

use tree_sitter::Node;

use super::super::util::{emit};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use body::{all_sends_same_recv, block_body, block_param_name, nested_block};
use fix::{param_span, recv_hits};

pub struct RedundantReceiverInWithOptions;

const MSG: &str = "Redundant receiver in `with_options`.";

fn with_options_block<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8])> {
    let send = node.parent().filter(|p| matches!(p.kind(), "call" | "command"))?;
    if call_method_name(source, send) != Some(b"with_options") {
        return None;
    }
    let param = block_param_name(source, node)?;
    if nested_block(node) {
        return None;
    }
    Some((node, param))
}

impl Cop for RedundantReceiverInWithOptions {
    fn name(&self) -> &'static str {
        "Rails/RedundantReceiverInWithOptions"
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
        let Some((block, param)) = with_options_block(source, node) else {
            return;
        };
        let body = block_body(block);
        if !all_sends_same_recv(source, body, param) {
            return;
        }
        for hit in recv_hits(source, body, param, MSG) {
            emit(self, source, hit, diagnostics, &mut corrections);
        }
        if let Some(params) = block.child_by_field_name("parameters") {
            let (start, end) = param_span(source, params);
            let _ = push_replace(&mut corrections, start, end, "", self.name());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantReceiverInWithOptions,
        "cops/rails/redundant_receiver_in_with_options"
    );
}

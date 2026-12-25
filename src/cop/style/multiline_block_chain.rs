//! Style/MultilineBlockChain — avoid chaining blocks across lines.

use tree_sitter::Node;

use crate::cop::shared::call_receiver;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MultilineBlockChain;

const MSG: &str = "Avoid multi-line chains of blocks.";

fn block_of_call<'a>(call: Node<'a>) -> Option<Node<'a>> {
    call.children(&mut call.walk())
        .find(|c| matches!(c.kind(), "block" | "do_block"))
}

fn is_multiline(node: Node<'_>) -> bool {
    node.start_position().row != node.end_position().row
}

/// Offense span: from the previous block's `end` keyword through this chain link.
fn chain_offense<'a>(_source: &SourceFile, node: Node<'a>) -> Option<(usize, usize)> {
    let parent = chain_parent(node)?;
    let prev_block = block_of_call(call_receiver(parent)?)?;
    if !is_multiline(prev_block) {
        return None;
    }
    // The closing token (`end` / `}`) starts the range, like RuboCop's
    // `receiver.loc.end.begin_pos .. send_node.end`.
    let end_token = closing_token(prev_block)?;
    Some((end_token.start_byte(), parent.end_byte()))
}

/// This node must be a block whose parent is a chained call.
fn chain_parent<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if !matches!(node.kind(), "block" | "do_block") {
        return None;
    }
    let parent = node.parent()?;
    matches!(parent.kind(), "call" | "command" | "command_call").then_some(parent)
}

fn closing_token<'a>(block: Node<'a>) -> Option<Node<'a>> {
    block.children(&mut block.walk()).find(|c| matches!(c.kind(), "end" | "}"))
}

impl Cop for MultilineBlockChain {
    fn name(&self) -> &'static str {
        "Style/MultilineBlockChain"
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
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end)) = chain_offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        diag.highlight_length = String::from_utf8_lossy(&source.as_bytes()[start..end])
            .lines()
            .next()
            .map_or(1, |l| l.chars().count());
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MultilineBlockChain, "cops/style/multiline_block_chain");
}

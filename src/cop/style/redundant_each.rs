//! Style/RedundantEach — drop chained redundant `each`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantEach;

const MSG: &str = "Remove redundant `each`.";
const MSG_WITH_INDEX: &str = "Use `with_index` to remove redundant `each`.";
const MSG_WITH_OBJECT: &str = "Use `with_object` to remove redundant `each`.";

fn has_block_pass(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| matches!(c.kind(), "block_argument" | "block_pass"))
}

fn prev_method<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let recv = call_receiver(node)?;
    if !matches!(recv.kind(), "call" | "command" | "command_call") {
        return None;
    }
    if recv
        .parent()
        .is_some_and(|p| matches!(p.kind(), "block" | "do_block"))
        || has_block_pass(recv)
    {
        return None;
    }
    call_method_name(source, recv)
}

fn redundant_prev(method: &[u8], prev: &[u8]) -> bool {
    if method == b"each" {
        matches!(prev, b"each" | b"each_with_index" | b"each_with_object" | b"reverse_each")
            || prev.starts_with(b"each_")
    } else {
        prev.starts_with(b"each_") || prev == b"reverse_each"
    }
}

fn message_for(method: &[u8]) -> &'static str {
    match method {
        b"each_with_index" => MSG_WITH_INDEX,
        b"each_with_object" => MSG_WITH_OBJECT,
        _ => MSG,
    }
}

fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'static str)> {
    let method = call_method_name(source, node)?;
    if !matches!(method, b"each" | b"each_with_index" | b"each_with_object") {
        return None;
    }
    if has_block_pass(node) {
        return None;
    }
    let prev = prev_method(source, node)?;
    if !redundant_prev(method, prev) {
        return None;
    }
    Some((method_node(node)?, message_for(method)))
}

impl Cop for RedundantEach {
    fn name(&self) -> &'static str {
        "Style/RedundantEach"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"each", b"each_with_index", b"each_with_object"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((sel, msg)) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(sel.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantEach, "cops/style/redundant_each");
}

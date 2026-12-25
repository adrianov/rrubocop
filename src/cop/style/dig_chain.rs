//! Style/DigChain — collapse chained `dig` calls into a single `dig`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DigChain;

impl Cop for DigChain {
    fn name(&self) -> &'static str {
        "Style/DigChain"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"dig"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if !is_dig_call(source, node) || is_chain_link(source, node) {
            return;
        }
        let Some(receiver) = call_receiver(node) else {
            return;
        };
        // A chain needs at least one deeper `dig` call.
        let Some(start) = chain_start(source, receiver) else {
            return;
        };
        let arguments = chain_arguments(source, node, receiver);
        // `...` forwarding arguments can only appear last.
        if forwarded_args_before_end(&arguments) {
            return;
        }
        report(self, source, start, &arguments, diagnostics);
    }
}

/// Only the top of the chain reports: skip nodes that are themselves the
/// receiver of another `dig` call.
fn is_chain_link(source: &SourceFile, node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        matches!(parent.kind(), "call" | "command")
            && call_method_name(source, parent) == Some(b"dig")
            && parent
                .child_by_field_name("receiver")
                .is_some_and(|r| r.id() == node.id())
    })
}

/// Selector byte of the deepest `dig` call in the chain.
fn chain_start(source: &SourceFile, receiver: Node<'_>) -> Option<usize> {
    let mut start = None;
    let mut current = receiver;
    while is_dig_call(source, current) {
        start = Some(selector_start(current));
        match call_receiver(current) {
            Some(recv) => current = recv,
            None => break,
        }
    }
    start
}

/// All chain arguments innermost-first.
fn chain_arguments<'a>(
    source: &SourceFile,
    node: Node<'a>,
    receiver: Node<'a>,
) -> Vec<Node<'a>> {
    let mut arguments = argument_nodes(node);
    let mut current = receiver;
    while is_dig_call(source, current) {
        let mut prev = arguments;
        arguments = argument_nodes(current);
        arguments.append(&mut prev);
        match call_receiver(current) {
            Some(recv) => current = recv,
            None => break,
        }
    }
    arguments
}

fn selector_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method").unwrap_or(node).start_byte()
}

fn report(
    cop: &DigChain,
    source: &SourceFile,
    start: usize,
    arguments: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let args_text = arguments
        .iter()
        .map(|a| text(source, *a))
        .collect::<Vec<_>>()
        .join(", ");
    let replacement = format!("dig({args_text})");
    let (line, col) = source.offset_to_line_col(start);
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!("Use `{replacement}` instead of chaining."),
    ));
}

/// Reference `dig?`: a `dig` call with at least one argument that is neither
/// a hash nor a block pass.
fn is_dig_call(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command") {
        return false;
    }
    if call_method_name(source, node) != Some(b"dig") {
        return false;
    }
    let args = argument_nodes(node);
    !args.is_empty()
        && args
            .iter()
            .all(|a| !matches!(a.kind(), "hash" | "block_argument"))
}

fn forwarded_args_before_end(arguments: &[Node<'_>]) -> bool {
    arguments
        .iter()
        .position(|a| a.kind() == "forward_argument" || a.kind() == "splat_argument")
        .is_some_and(|idx| idx < arguments.len().saturating_sub(1))
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DigChain, "cops/style/dig_chain");
}

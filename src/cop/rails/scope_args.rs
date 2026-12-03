//! Rails/ScopeArgs — scope second arg must be lambda/proc, not a bare send.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ScopeArgs;

const MSG: &str = "Use `lambda`/`proc` instead of a plain method call.";

fn plain_send_arg<'a>(source: &SourceFile, second: Node<'a>) -> Option<Node<'a>> {
    if !matches!(second.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let name = call_method_name(source, second)?;
    if matches!(name, b"lambda" | b"proc") {
        return None;
    }
    Some(second)
}

fn scope_send_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node) != Some(b"scope") {
        return None;
    }
    // RuboCop `(send nil? :scope _ $send)` — no receiver.
    if call_receiver(node).is_some() {
        return None;
    }
    plain_send_arg(source, argument_nodes(node).get(1).copied()?)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let arg = scope_send_arg(source, node)?;
    Some(Hit::node(arg, MSG.to_string()).edit(
        arg.start_byte(),
        arg.end_byte(),
        format!("-> {{ {} }}", node_text(source, arg)),
    ))
}

impl Cop for ScopeArgs {
    fn name(&self) -> &'static str {
        "Rails/ScopeArgs"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"scope"]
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
    crate::cop_fixture_tests!(ScopeArgs, "cops/rails/scope_args");
}

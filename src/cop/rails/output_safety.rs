//! Rails/OutputSafety — flag `html_safe` / `raw` / `safe_concat`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct OutputSafety;

const MSG: &str = "Tagging a string as html safe may be a security risk.";

fn is_plain_string(node: Node<'_>) -> bool {
    match node.kind() {
        "string" => {
            let mut cur = node.walk();
            node.named_children(&mut cur)
                .all(|c| matches!(c.kind(), "string_content" | "escape_sequence"))
        }
        "heredoc_beginning" | "heredoc_body" => true,
        _ => false,
    }
}

fn i18n_name(name: Option<&[u8]>) -> bool {
    matches!(name, Some(b"t" | b"translate" | b"l" | b"localize"))
}

fn i18n_call(source: &SourceFile, node: Node<'_>) -> bool {
    if matches!(node.kind(), "call" | "command") && i18n_name(call_method_name(source, node)) {
        return true;
    }
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| i18n_call(source, c))
}

fn html_safe(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"html_safe")
        && call_receiver(node).is_some()
        && argument_nodes(node).is_empty()
}

fn raw_cmd(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"raw")
        && call_receiver(node).is_none()
        && argument_nodes(node).len() == 1
}

fn safe_concat(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"safe_concat") && argument_nodes(node).len() == 1
}

fn is_risky(source: &SourceFile, node: Node<'_>) -> bool {
    (html_safe(source, node) || raw_cmd(source, node) || safe_concat(source, node))
        && !call_receiver(node).is_some_and(is_plain_string)
        && !i18n_call(source, node)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !is_risky(source, node) {
        return None;
    }
    Some(Hit::node(method_node(node).unwrap_or(node), MSG.to_string()))
}

impl Cop for OutputSafety {
    fn name(&self) -> &'static str {
        "Rails/OutputSafety"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"html_safe", b"raw", b"safe_concat"]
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
    crate::cop_fixture_tests!(OutputSafety, "cops/rails/output_safety");
}

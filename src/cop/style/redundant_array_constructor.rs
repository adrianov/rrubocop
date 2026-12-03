//! Style/RedundantArrayConstructor — drop redundant `Array(...)` / `Array.new([])`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantArrayConstructor;

const MSG: &str = "Remove the redundant `Array` constructor.";

fn sole_array_arg(node: Node<'_>) -> Option<Node<'_>> {
    let args = argument_nodes(node);
    let arg = *args.first()?;
    (args.len() == 1 && arg.kind() == "array").then_some(arg)
}

fn array_const(source: &SourceFile, node: Node<'_>) -> bool {
    call_receiver(node).is_some_and(|r| is_const_named(source, r, b"Array"))
}

fn kernel_array<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    if call_method_name(source, node)? != b"Array" || call_receiver(node).is_some() {
        return None;
    }
    let arg = sole_array_arg(node)?;
    Some((
        node.child_by_field_name("method").unwrap_or(node),
        node_text(source, arg),
    ))
}

fn array_new<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    if call_method_name(source, node)? != b"new" || !array_const(source, node) {
        return None;
    }
    let arg = sole_array_arg(node)?;
    Some((call_receiver(node)?, node_text(source, arg)))
}

fn array_index<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    if call_method_name(source, node)? != b"[]" || !array_const(source, node) {
        return None;
    }
    let inner = argument_nodes(node)
        .iter()
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ");
    Some((call_receiver(node)?, format!("[{inner}]")))
}

fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    kernel_array(source, node)
        .or_else(|| array_new(source, node))
        .or_else(|| array_index(source, node))
}

impl Cop for RedundantArrayConstructor {
    fn name(&self) -> &'static str {
        "Style/RedundantArrayConstructor"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"Array", b"new", b"[]"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((highlight, replacement)) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(highlight.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            replacement,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantArrayConstructor, "cops/style/redundant_array_constructor");
}

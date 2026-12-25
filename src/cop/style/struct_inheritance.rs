//! Style/StructInheritance — don't extend `Struct.new` instances; use a block.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod edits;

use edits::struct_corrections;

pub struct StructInheritance;

const MSG: &str =
    "Don't extend an instance initialized by `Struct.new`. Use a block to customize the struct.";

/// `nil`/cbase-rooted `Struct` constant read.
fn struct_const(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == b"Struct",
        "scope_resolution" => node_bytes(source, node) == b"::Struct",
        _ => false,
    }
}

/// `Struct.new(…)` — optionally block-wrapped.
fn struct_new<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if matches!(node.kind(), "block" | "do_block") {
        let mut cur = node.walk();
        let call = node
            .children(&mut cur)
            .find(|c| matches!(c.kind(), "call" | "command"))?;
        return struct_new(source, call);
    }
    if call_method_name(source, node)? != b"new" {
        return None;
    }
    call_receiver(node)
        .is_some_and(|recv| struct_const(source, recv))
        .then_some(node)
}

fn anonymous_tokens<'a>(source: &'a SourceFile, node: Node<'a>, text: &'a [u8]) -> Vec<Node<'a>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| !c.is_named() && node_bytes(source, *c) == text)
        .collect()
}

fn struct_report(
    cop: &StructInheritance,
    source: &SourceFile,
    node: Node<'_>,
    parent: Node<'_>,
    call: Node<'_>,
    is_block: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = parent.end_byte() - parent.start_byte();
    if let Some(corr) = corrections.as_deref_mut() {
        for (start, end, text) in struct_corrections(source, node, parent, is_block) {
            corr.push(Correction {
                start,
                end,
                replacement: text,
                cop_name: cop.name(),
                cop_index: 0,
            });
        }
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for StructInheritance {
    fn name(&self) -> &'static str {
        "Style/StructInheritance"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(superclass) = node.child_by_field_name("superclass") else {
            return;
        };
        let Some(parent) = superclass
            .child_by_field_name("value")
            .or_else(|| superclass.named_child(0))
        else {
            return;
        };
        let Some(call) = struct_new(source, parent) else {
            return;
        };
        let is_block = matches!(parent.kind(), "block" | "do_block");
        struct_report(
            self,
            source,
            node,
            parent,
            call,
            is_block,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(StructInheritance, "cops/style/struct_inheritance");
}

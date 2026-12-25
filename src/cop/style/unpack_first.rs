//! Style/UnpackFirst — `unpack1` instead of `unpack(...).first` / `[0]` / `.slice(0)` / `.at(0)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UnpackFirst;

const RESTRICT: [&[u8]; 4] = [b"first", b"[]", b"slice", b"at"];

fn is_int(source: &SourceFile, node: Node<'_>, text: &[u8]) -> bool {
    node.kind() == "integer" && node_bytes(source, node) == text
}

/// `(int 0)` — `-1` is a `unary` node, so a bare text check is enough here.
fn zero(source: &SourceFile, node: Node<'_>) -> bool {
    is_int(source, node, b"0")
}

/// `…unpack(…)` with exactly one argument.
fn unpack_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_method_name(source, node)? != b"unpack" || argument_nodes(node).len() != 1 {
        return None;
    }
    Some(node)
}

/// Offense starts at the inner `unpack` selector (reference: `unpack_call.loc.selector`).
fn unpack_selector<'a>(unpack: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    Some((unpack, unpack.child_by_field_name("method")?))
}

/// `…unpack(...)[0]` form.
fn reference_offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let object = node.child_by_field_name("object")?;
    let unpack = unpack_call(source, object)?;
    let mut cur = node.walk();
    let indices: Vec<Node<'_>> = node
        .children(&mut cur)
        .filter(|c| c.is_named() && c.id() != object.id())
        .collect();
    if !matches!(indices.as_slice(), [arg] if zero(source, *arg)) {
        return None;
    }
    unpack_selector(unpack)
}

/// `unpack(...).first` / `.slice(0)` / `.at(0)` form.
fn call_offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let name = call_method_name(source, node)?;
    if !RESTRICT.contains(&name) {
        return None;
    }
    let unpack = unpack_call(source, call_receiver(node)?)?;
    let args = argument_nodes(node);
    let matched = if name == b"first" {
        args.is_empty()
    } else {
        matches!(args.as_slice(), [arg] if zero(source, *arg))
    };
    if !matched {
        return None;
    }
    unpack_selector(unpack)
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if node.kind() == "element_reference" {
        return reference_offense(source, node);
    }
    call_offense(source, node)
}

fn push_unpack1_edits(
    corr: &mut Vec<Correction>,
    node: Node<'_>,
    unpack: Node<'_>,
    sel_start: usize,
    cop_name: &'static str,
) {
    corr.push(Correction {
        start: sel_start,
        end: sel_start + b"unpack".len(),
        replacement: "unpack1".into(),
        cop_name,
        cop_index: 0,
    });
    corr.push(Correction {
        start: unpack.end_byte(),
        end: node.end_byte(),
        replacement: String::new(),
        cop_name,
        cop_index: 0,
    });
}

fn unpack1_message(
    source: &SourceFile,
    node: Node<'_>,
    unpack: Node<'_>,
    sel_start: usize,
) -> String {
    let bytes = source.as_bytes();
    let unpack_arg = argument_nodes(unpack)[0];
    let format_src =
        String::from_utf8_lossy(&bytes[unpack_arg.start_byte()..unpack_arg.end_byte()]);
    let current = String::from_utf8_lossy(&bytes[sel_start..node.end_byte()]);
    format!("Use `unpack1({format_src})` instead of `{current}`.")
}

fn unpack1_report(
    cop: &UnpackFirst,
    source: &SourceFile,
    node: Node<'_>,
    unpack: Node<'_>,
    selector: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let sel_start = selector.start_byte();
    let msg = unpack1_message(source, node, unpack, sel_start);
    let (line, col) = source.offset_to_line_col(sel_start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node.end_byte() - sel_start;
    if let Some(corr) = corrections.as_deref_mut() {
        push_unpack1_edits(corr, node, unpack, sel_start, cop.name());
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for UnpackFirst {
    fn name(&self) -> &'static str {
        "Style/UnpackFirst"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"first", b"[]", b"slice", b"at"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 2.4 {
            return;
        }
        let Some((unpack, selector)) = offense(source, node) else {
            return;
        };
        unpack1_report(
            self,
            source,
            node,
            unpack,
            selector,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnpackFirst, "cops/style/unpack_first");
}

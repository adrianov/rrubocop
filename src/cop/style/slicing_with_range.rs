//! Style/SlicingWithRange — redundant / endless / beginless slicing ranges.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod arms;

use arms::{Arm, arm_edit, classify};

pub struct SlicingWithRange;

/// Sole index argument of an `element_reference` (receiver excluded).
fn index_args<'a>(_source: &'a SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    let object = node.child_by_field_name("object");
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| c.is_named() && Some(c.id()) != object.map(|o| o.id()))
        .collect()
}

fn bracket_span(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    let mut cur = node.walk();
    let open = node
        .children(&mut cur)
        .find(|c| !c.is_named() && node_bytes(source, *c) == b"[")?
        .start_byte();
    Some((open, node.end_byte()))
}

/// Dotted `x.[](arg)` offense span: from the `.` to the call end
/// (parser's `loc.dot.join(end)`).
fn dotted_span(_source: &SourceFile, node: Node<'_>) -> Option<(usize, usize)> {
    Some((call_receiver(node)?.end_byte(), node.end_byte()))
}

fn parenthesized_args(source: &SourceFile, node: Node<'_>) -> bool {
    node.child_by_field_name("arguments")
        .is_some_and(|args| source.as_bytes()[args.start_byte()] == b'(')
}

/// `(dotted call?, sole range argument)` for `x[i..j]` / `x.[](i..j)`.
fn sliced_range<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(bool, Node<'a>)> {
    if node.kind() == "element_reference" {
        let args = index_args(source, node);
        match args.as_slice() {
            [only] => Some((false, *only)),
            _ => None,
        }
    } else if call_method_name(source, node) == Some(b"[]") {
        let args = argument_nodes(node);
        match args.as_slice() {
            [only] => Some((true, *only)),
            _ => None,
        }
    } else {
        None
    }
}

fn offense_span(source: &SourceFile, node: Node<'_>, dotted: bool) -> Option<(usize, usize)> {
    if dotted {
        dotted_span(source, node)
    } else {
        bracket_span(source, node)
    }
}

/// Classifiable sole-range slice.
fn slice_offense<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    ruby_version: f64,
) -> Option<(bool, Node<'a>, Arm)> {
    let (dotted, range_node) = sliced_range(source, node)?;
    if range_node.kind() != "range" {
        return None;
    }
    let arm = classify(source, range_node, ruby_version)?;
    Some((dotted, range_node, arm))
}

fn report_removal(
    cop: &SlicingWithRange,
    source: &SourceFile,
    span_start: usize,
    span_end: usize,
    msg: String,
    removal: std::ops::Range<usize>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(span_start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = span_end - span_start;
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: removal.start,
            end: removal.end,
            replacement: String::new(),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for SlicingWithRange {
    fn name(&self) -> &'static str {
        "Style/SlicingWithRange"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["element_reference", "call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"[]"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let ruby_version = config.get_f64("TargetRubyVersion", 2.7);
        if ruby_version < 2.6 {
            return;
        }
        let Some((dotted, range_node, arm)) = slice_offense(source, node, ruby_version) else {
            return;
        };
        let Some((span_start, span_end)) = offense_span(source, node, dotted) else {
            return;
        };
        let span_src =
            String::from_utf8_lossy(&source.as_bytes()[span_start..span_end]).into_owned();
        // Unparenthesized `x.[] x..-1` changes semantics when rewritten.
        let dotted_partial = dotted && !parenthesized_args(source, node);
        let Some((msg, removal)) = arm_edit(
            source,
            node,
            range_node,
            (span_start, span_end),
            &span_src,
            arm,
            dotted_partial,
        ) else {
            return;
        };
        report_removal(
            self,
            source,
            span_start,
            span_end,
            msg,
            removal,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SlicingWithRange, "cops/style/slicing_with_range");
}

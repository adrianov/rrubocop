//! Style/MinMax — use `Enumerable#minmax` over paired `min`/`max`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MinMax;

const MSG: &str = "Use `{receiver}.minmax` instead of `{offender}`.";

/// The `(min, max)` pair of same-receiver argument-less calls, if this node
/// is an array literal or a multi-value `return` carrying exactly that.
fn min_max_pair<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let items = match node.kind() {
        "array" => named_elements(node),
        "return" => node
            .children(&mut node.walk())
            .find(|c| c.kind() == "argument_list")
            .map(named_elements)?,
        _ => return None,
    };
    match items.as_slice() {
        [min, max] => min_max_of_pair(source, *min, *max, items[0]),
        _ => None,
    }
}

/// Validates that the two elements are same-receiver `min`/`max` calls.
fn min_max_of_pair<'a>(
    source: &SourceFile,
    min: Node<'a>,
    max: Node<'a>,
    min_call: Node<'a>,
) -> Option<(Node<'a>, Node<'a>)> {
    if call_method_name(source, min)? != b"min" || call_method_name(source, max)? != b"max" {
        return None;
    }
    let (min_recv, max_recv) = (call_receiver(min)?, call_receiver(max)?);
    if node_bytes(source, min_recv) != node_bytes(source, max_recv) {
        return None;
    }
    Some((min_recv, min_call))
}

fn named_elements(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

impl Cop for MinMax {
    fn name(&self) -> &'static str {
        "Style/MinMax"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["array", "return"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((recv, min_call)) = min_max_pair(source, node) else {
            return;
        };
        let (start, offender_range) = offense_anchor(node, min_call);
        let end = node.end_byte();
        let mut diag = self.build_diagnostic(source, node, recv, start, offender_range);
        diag.correctable = true;
        if corrections.is_some() {
            let fix = format!("{}.minmax", recv_text(source, recv));
            push_replace(&mut corrections, start, end, fix, self.name());
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

// Reference: array form anchors at `[`, return form at the first arg.
fn offense_anchor(node: Node<'_>, min_call: Node<'_>) -> (usize, (usize, usize)) {
    if node.kind() == "return" {
        // `return foo.min, foo.max` — quoted args only, anchored at the first.
        (min_call.start_byte(), (min_call.start_byte(), node.end_byte()))
    } else {
        (node.start_byte(), (node.start_byte(), node.end_byte()))
    }
}

fn recv_text(source: &SourceFile, recv: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, recv)).into_owned()
}

impl MinMax {
    fn build_diagnostic(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        recv: Node<'_>,
        start: usize,
        offender_range: (usize, usize),
    ) -> Diagnostic {
        let offender =
            String::from_utf8_lossy(&source.as_bytes()[offender_range.0..offender_range.1]).into_owned();
        let receiver = recv_text(source, recv);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag =
            self.diagnostic(source, line, col, MSG.replace("{receiver}", &receiver).replace("{offender}", &offender));
        diag.highlight_length = highlight_len(source, start, node.end_byte());
        diag
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MinMax, "cops/style/min_max");
}

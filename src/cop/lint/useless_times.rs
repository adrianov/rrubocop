//! Lint/UselessTimes — `0.times` / `1.times` never (or once) yield.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/useless_times.rb

mod replacement;

use replacement::*;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};

use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};

use crate::parse::source::SourceFile;

pub struct UselessTimes;

fn node_text<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    std::str::from_utf8(&source.as_bytes()[node.start_byte()..node.end_byte()])
        .unwrap_or_default()
}

/// Literal receiver value: `integer`, or `-integer` (RuboCop folds `-1.times`
/// into `(int -1).times`, so the count keeps its sign).
fn receiver_count(source: &SourceFile, receiver: Node<'_>) -> Option<i64> {
    match receiver.kind() {
        "integer" => parse_int(source, receiver).map(|v| v as i64),
        "unary" => {
            let operator = receiver.child_by_field_name("operator")?;
            if node_text(source, operator) != "-" {
                return None;
            }
            let operand = receiver.child_by_field_name("operand")?;
            if operand.kind() != "integer" {
                return None;
            }
            parse_int(source, operand).map(|v| -(v as i64))
        }
        _ => None,
    }
}

fn parse_int(source: &SourceFile, node: Node<'_>) -> Option<u64> {
    node_text(source, node).replace('_', "").parse().ok()
}

/// Symbol of `&:proc` — the sole `block_argument` in an argument list.
fn block_argument_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let block_arg = block_argument(node)?;
    let sym = symbol_of(block_arg)?;
    Some(node_text(source, sym).trim_start_matches(':').to_string())
}

fn block_argument(node: Node<'_>) -> Option<Node<'_>> {
    let args = node.child_by_field_name("arguments")?;
    let mut cur = args.walk();
    args.named_children(&mut cur)
        .find(|c| c.kind() == "block_argument")
}

fn symbol_of(block_arg: Node<'_>) -> Option<Node<'_>> {
    let mut cur = block_arg.walk();
    block_arg
        .children(&mut cur)
        .find(|c| c.kind() == "simple_symbol")
}

fn line_start_of(source: &SourceFile, offset: usize) -> usize {
    source.as_bytes()[..offset]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |pos| pos + 1)
}

/// `true` when nothing but whitespace precedes the node on its line.
fn own_line(source: &SourceFile, node: Node<'_>) -> bool {
    source.as_bytes()[line_start_of(source, node.start_byte())..node.start_byte()]
        .iter()
        .all(|b| b.is_ascii_whitespace())
}

fn report_useless_times(
    cop: &UselessTimes,
    source: &SourceFile,
    node: Node<'_>,
    block: Option<Node<'_>>,
    proc_name: Option<String>,
    count: i64,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let message = format!("Useless call to `{count}.times` detected.");
    let mut diag = cop.diagnostic(source, line, col, message);
    diag.highlight_length = node.end_byte() - node.start_byte();

    // Corrections follow the reference: whole-line removal when the loop
    // never runs, proc name for `&:sym`, dedented body for a block.
    if let Some(edit) = correction_edit(source, node, block, proc_name, count) {
        diag.correctable = true;
        diag.corrected = push_replace(&mut corrections, edit.0, edit.1, edit.2, cop.name());
    }
    diagnostics.push(diag);
}

fn line_end_of(source: &SourceFile, node: Node<'_>) -> usize {
    source.as_bytes()[node.end_byte()..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(node.end_byte(), |pos| node.end_byte() + pos + 1)
}

fn whole_line_removal(source: &SourceFile, node: Node<'_>) -> Option<(usize, usize, String)> {
    Some((line_start_of(source, node.start_byte()), line_end_of(source, node), String::new()))
}

fn editable_line(source: &SourceFile, node: Node<'_>) -> bool {
    let parent_is_call = node
        .parent()
        .is_some_and(|p| matches!(p.kind(), "call" | "command" | "command_call"));
    own_line(source, node) && !parent_is_call
}

fn never_runs(source: &SourceFile, block: Option<Node<'_>>, count: i64) -> bool {
    count < 1
        || block
            .and_then(|b| b.child_by_field_name("body"))
            .is_none_or(|body| node_text(source, body).bytes().all(|b| b.is_ascii_whitespace()))
}

fn correction_edit(
    source: &SourceFile,
    node: Node<'_>,
    block: Option<Node<'_>>,
    proc_name: Option<String>,
    count: i64,
) -> Option<(usize, usize, String)> {
    if !editable_line(source, node) {
        return None;
    }
    if never_runs(source, block, count) {
        return whole_line_removal(source, node);
    }
    if let Some(name) = proc_name {
        return Some((node.start_byte(), node.end_byte(), name));
    }
    block
        .and_then(|b| block_replacement(source, b))
        .map(|text| (node.start_byte(), node.end_byte(), text))
}

impl Cop for UselessTimes {
    fn name(&self) -> &'static str {
        "Lint/UselessTimes"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"times"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(receiver) = node.child_by_field_name("receiver") else {
            return;
        };
        let Some(count) = receiver_count(source, receiver) else {
            return;
        };
        if count > 1 {
            return;
        }
        let block = node.child_by_field_name("block");
        let proc_name = block_argument_name(source, node);
        report_useless_times(
            self,
            source,
            node,
            block,
            proc_name,
            count,
            diagnostics,
            corrections.as_deref_mut(),
        );
    }
}

#[cfg(test)]

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UselessTimes, "cops/lint/useless_times");
}

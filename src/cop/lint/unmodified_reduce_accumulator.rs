//! Lint/UnmodifiedReduceAccumulator — `reduce` body never touches `acc`.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/unmodified_reduce_accumulator.rb

mod modify;
mod params;
mod usage;
mod values;

use modify::*;
use params::*;
use usage::*;
use values::*;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_safe_navigation, node_bytes, node_text};

use crate::cop::{Cop, CopConfig};

use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};

use crate::parse::source::SourceFile;

pub struct UnmodifiedReduceAccumulator;

/// Marker in `expression_values` for an undetermined value (0-arg call).

/// Marker in `expression_values` for an undetermined value (0-arg call).
const UNDETERMINED: &str = "\0undetermined";

/// Kinds accepted by `element_modified?`'s `<{%...}>` argument pattern.

/// Kinds accepted by `element_modified?`'s `<{%...}>` argument pattern.
const VALUE_KINDS: [&str; 6] = [
    "instance_variable",
    "global_variable",
    "class_variable",
    "identifier",
    "call",
    "command",
];

fn is_block(node: Node<'_>) -> bool {
    matches!(node.kind(), "block" | "do_block")
}

fn block_body(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body")
}

fn any_node(source: &SourceFile, node: Node<'_>, pred: &impl Fn(Node<'_>) -> bool) -> bool {
    if pred(node) {
        return true;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|child| any_node(source, child, pred))
}

fn push_offense(
    cop: &UnmodifiedReduceAccumulator,
    source: &SourceFile,
    start: usize,
    end: usize,
    msg: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = end - start;
    diagnostics.push(diag);
}

fn reduce_method_name(source: &SourceFile, call: Node<'_>) -> Option<&'static str> {
    match call_method_name(source, call) {
        Some(b"reduce") => Some("reduce"),
        Some(b"inject") => Some("inject"),
        _ => None,
    }
}

fn block_param_names(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> (Option<String>, Option<String>) {
    match node.child_by_field_name("parameters") {
        Some(params) => param_names(source, params),
        None if config.get_f64("TargetRubyVersion", 2.7) >= 2.7 => anonymous_params(source, node),
        _ => (None, None),
    }
}

fn is_unmodified_return(source: &SourceFile, body: Node<'_>, values: &[Node<'_>], accum: &str, elem: &str) -> bool {
    let modified = any_node(source, body, &|n| element_modified(source, n, elem));
    let returns_acc = values
        .iter()
        .any(|v| scan_roots(*v).iter().any(|r| lvar_used(source, *r, accum)));
    !(modified || returns_acc)
}

fn offending_return_spans(source: &SourceFile, values: &[Node<'_>], elem: &str) -> Vec<(usize, usize)> {
    values
        .iter()
        .filter(|v| !acceptable_return(source, **v, elem))
        .map(|v| (v.start_byte(), v.end_byte()))
        .collect()
}

fn report_unmodified_returns(
    cop: &UnmodifiedReduceAccumulator,
    source: &SourceFile,
    body: Node<'_>,
    values: &[Node<'_>],
    accum: &str,
    elem: &str,
    method: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !is_unmodified_return(source, body, values, accum, elem) {
        return;
    }
    for (start, end) in offending_return_spans(source, values, elem) {
        push_offense(cop, source, start, end, message(method, accum), diagnostics);
    }
}

impl Cop for UnmodifiedReduceAccumulator {
    fn name(&self) -> &'static str {
        "Lint/UnmodifiedReduceAccumulator"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["do_block", "block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(call) = node.parent() else {
            return;
        };
        let Some(method) = reduce_method_name(source, call) else {
            return;
        };
        let Some(body) = block_body(node) else {
            return;
        };
        let statements = statements_of(body);
        if statements.is_empty() {
            return;
        }
        let (Some(accum), Some(elem)) = block_param_names(source, node, config) else {
            return;
        };
        let values = return_values(node, &statements);

        if let Some((offender, msg)) =
            accumulator_index_return(source, &values, &accum, &elem, method)
        {
            push_offense(self, source, offender.start_byte(), offender.end_byte(), msg, diagnostics);
            return;
        }
        report_unmodified_returns(self, source, body, &values, &accum, &elem, method, diagnostics);
    }
}

#[cfg(test)]

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnmodifiedReduceAccumulator, "cops/lint/unmodified_reduce_accumulator");
}

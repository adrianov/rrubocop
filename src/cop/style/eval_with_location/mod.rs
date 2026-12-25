//! Style/EvalWithLocation — pass `__FILE__`/`__LINE__` to eval methods.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/eval_with_location.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod helpers;

use helpers::{
    expected_line, first_line, fmt_msg, is_eval_method, is_string_code, kernel_receiver,
    line_matches, missing_line_str, skippable_line_form, special_file, string_first_line,
};

pub struct EvalWithLocation;

const EVAL_METHODS: &[&[u8]] = &[
    b"eval",
    b"class_eval",
    b"module_eval",
    b"instance_eval",
];

impl Cop for EvalWithLocation {
    fn name(&self) -> &'static str {
        "Style/EvalWithLocation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        EVAL_METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(method) = is_eval_method(source, node) else {
            return;
        };
        let is_eval = method == "eval";
        // Only `eval` without receiver (or Kernel.eval).
        if is_eval && !kernel_receiver(source, node) {
            return;
        }
        let Some(code) = argument_nodes(node).into_iter().next() else {
            return;
        };
        if !is_string_code(code) {
            return;
        }
        check_arguments(self, source, node, method, code, is_eval, corrections, diagnostics);
    }
}

/// Dispatch on which of the `__FILE__` / `__LINE__` arguments are present.
fn check_arguments(
    cop: &EvalWithLocation,
    source: &SourceFile,
    node: Node<'_>,
    method: &str,
    code: Node<'_>,
    is_eval: bool,
    corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let args = argument_nodes(node);
    let base = if is_eval { 2 } else { 1 };
    let mut corr = corrections;
    match (args.get(base).copied(), args.get(base + 1).copied()) {
        (Some(f), Some(l)) => {
            check_file(cop, source, method, f, diagnostics, &mut corr);
            check_line(cop, source, method, code, l, diagnostics, &mut corr);
        }
        (Some(f), None) => {
            check_file(cop, source, method, f, diagnostics, &mut corr);
            let missing = missing_line_str(source, node, code);
            register_offense(
                cop,
                source,
                node,
                method,
                Some(format!(", {missing}")),
                diagnostics,
                &mut corr,
            );
        }
        _ => check_without_line(cop, source, node, method, code, is_eval, &args, diagnostics, &mut corr),
    }
}

/// Neither `__FILE__` nor `__LINE__` given: demand both, or a binding.
fn check_without_line(
    cop: &EvalWithLocation,
    source: &SourceFile,
    node: Node<'_>,
    method: &str,
    code: Node<'_>,
    is_eval: bool,
    args: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let with_binding = !is_eval || args.len() >= 2;
    let insert = if with_binding {
        let missing = missing_line_str(source, node, code);
        Some(format!(", __FILE__, {missing}"))
    } else {
        None
    };
    register_offense(cop, source, node, method, insert, diagnostics, corrections);
}

fn check_file(
    cop: &EvalWithLocation,
    source: &SourceFile,
    method: &str,
    file_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if special_file(source, file_node) {
        return;
    }
    let actual = String::from_utf8_lossy(node_bytes(source, file_node));
    let msg = fmt_msg(
        method,
        "Incorrect file for `%method`; use `__FILE__` instead of `%actual`.",
        "",
        &actual,
    );
    report_node(cop, source, file_node, &msg, Some("__FILE__".into()), diagnostics, corrections);
}

fn check_line(
    cop: &EvalWithLocation,
    source: &SourceFile,
    method: &str,
    code: Node<'_>,
    line_node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    // Skip variables and any call-like/binary that is not `__LINE__ + N`.
    if skippable_line_form(source, line_node) {
        return;
    }
    let diff = (string_first_line(code) as i64) - (first_line(line_node) as i64);
    if line_matches(source, line_node, diff) {
        return;
    }
    let actual = String::from_utf8_lossy(node_bytes(source, line_node));
    let expected = expected_line(diff);
    let msg = fmt_msg(
        method,
        "Incorrect line number for `%method`; use `%expected` instead of `%actual`.",
        &expected,
        &actual,
    );
    report_node(
        cop,
        source,
        line_node,
        &msg,
        Some(expected),
        diagnostics,
        corrections,
    );
}

fn register_offense(
    cop: &EvalWithLocation,
    source: &SourceFile,
    node: Node<'_>,
    method: &str,
    insert: Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = if method == "eval" {
        "Pass a binding, `__FILE__`, and `__LINE__` to `eval`.".to_string()
    } else {
        format!("Pass `__FILE__` and `__LINE__` to `{method}`.")
    };
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(insert) = insert {
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.end_byte(),
                end: node.end_byte(),
                replacement: insert,
                cop_name: cop.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn report_node(
    cop: &EvalWithLocation,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    replace: Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = node.end_byte() - node.start_byte();
    if let Some(replacement) = replace {
        if push_replace(corrections, node.start_byte(), node.end_byte(), replacement, cop.name()) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(EvalWithLocation, "cops/style/eval_with_location");
}

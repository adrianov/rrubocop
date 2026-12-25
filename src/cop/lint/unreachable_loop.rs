//! Lint/UnreachableLoop — loop bodies whose every path exits the loop.
//!
//! Reference: rubocop 1.77.0 lib/rubocop/cop/lint/unreachable_loop.rb

mod scan;

use scan::{break_statement, child_statements, conditional_continue, preceded_by_continue};

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant};

use crate::cop::{Cop, CopConfig};

use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};

use crate::parse::source::SourceFile;

pub struct UnreachableLoop;

const MSG: &str = "This loop will have at most one iteration.";

/// `Enumerable.instance_methods` + `each` + `Enumerator` methods.
const LOOP_METHODS: &[&[u8]] = &[
    b"all?",
    b"any?",
    b"chain",
    b"chunk",
    b"chunk_while",
    b"collect",
    b"collect_concat",
    b"compact",
    b"count",
    b"cycle",
    b"detect",
    b"drop",
    b"drop_while",
    b"each",
    b"each_cons",
    b"each_entry",
    b"each_slice",
    b"each_with_index",
    b"each_with_object",
    b"entries",
    b"filter",
    b"filter_map",
    b"find",
    b"find_all",
    b"find_index",
    b"first",
    b"flat_map",
    b"grep",
    b"grep_v",
    b"group_by",
    b"include?",
    b"inject",
    b"lazy",
    b"map",
    b"map!",
    b"max",
    b"max_by",
    b"member?",
    b"min",
    b"min_by",
    b"minmax",
    b"minmax_by",
    b"none?",
    b"one?",
    b"partition",
    b"reduce",
    b"reject",
    b"reject!",
    b"reverse_each",
    b"select",
    b"select!",
    b"slice_after",
    b"slice_before",
    b"slice_when",
    b"sort",
    b"sort_by",
    b"sum",
    b"take",
    b"take_while",
    b"tally",
    b"to_a",
    b"to_h",
    b"to_set",
    b"uniq",
    b"zip",
    // ENUMERATOR_METHODS
    b"downto",
    b"loop",
    b"times",
    b"upto",
];

/// `raise fail throw exit exit! abort` — any of these breaks the loop.
const BREAK_COMMANDS: [&[u8]; 6] = [b"raise", b"fail", b"throw", b"exit", b"exit!", b"abort"];

const LOOP_KINDS: [&str; 5] = ["while", "until", "while_modifier", "until_modifier", "for"];

fn node_text<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    &source.as_bytes()[node.start_byte()..node.end_byte()]
}

fn binary_operator<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    node.child_by_field_name("operator")
        .map(|op| node_text(source, op))
}

fn allowed_patterns(config: &CopConfig) -> Vec<String> {
    let raw = config
        .options
        .get("AllowedPatterns")
        .or_else(|| config.options.get("IgnoredPatterns"));
    let Some(seq) = raw.and_then(|v| v.as_sequence()) else {
        return vec![r"(exactly|at_least|at_most)\(\d+\)\.times".to_string()];
    };
    seq.iter()
        .filter_map(|v| v.as_str())
        .map(|s| s.trim_matches('/').to_string())
        .collect()
}

fn matches_allowed_pattern(source: &SourceFile, call: Node<'_>, config: &CopConfig) -> bool {
    let text = String::from_utf8_lossy(node_text(source, call));
    allowed_patterns(config)
        .iter()
        .any(|p| regex::Regex::new(p).is_ok_and(|re| re.is_match(&text)))
}

fn is_loop_method(source: &SourceFile, node: Node<'_>) -> bool {
    if !matches!(node.kind(), "call" | "command" | "command_call") {
        return false;
    }
    let Some(method) = call_method_name(source, node) else {
        return false;
    };
    method.starts_with(b"each_") || LOOP_METHODS.contains(&method)
}

fn loop_statements(node: Node<'_>) -> Vec<Node<'_>> {
    match node.kind() {
        "block" | "do_block" => {
            let Some(body) = node.child_by_field_name("body") else {
                return Vec::new();
            };
            child_statements(body)
        }
        "while" | "until" | "for" => {
            let Some(body) = node.child_by_field_name("body") else {
                return Vec::new();
            };
            child_statements(body)
        }
        "while_modifier" | "until_modifier" => {
            let Some(body) = node.child_by_field_name("body") else {
                return Vec::new();
            };
            if matches!(body.kind(), "begin" | "parenthesized_statements") {
                child_statements(body)
            } else {
                vec![body]
            }
        }
        _ => Vec::new(),
    }
}

fn is_single_iteration_loop(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    LOOP_KINDS.contains(&node.kind())
        || (matches!(node.kind(), "block" | "do_block")
            && is_block_loop(source, node, config).is_some())
}

/// Offense span: block loops report on the whole call+block node.
fn report_exit(
    cop: &UnreachableLoop,
    source: &SourceFile,
    node: Node<'_>,
    statements: &[Node<'_>],
    stmt: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let index = statements.iter().position(|s| *s == stmt);
    if preceded_by_continue(source, statements, index) || conditional_continue(source, stmt) {
        return;
    }
    let (start, end) = offense_span(node);
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = first_line_width(source, start, end);
    diagnostics.push(diag);
}

fn offense_span(node: Node<'_>) -> (usize, usize) {
    if matches!(node.kind(), "block" | "do_block") {
        let call = node.parent().unwrap_or(node);
        (call.start_byte(), node.end_byte())
    } else {
        (node.start_byte(), node.end_byte())
    }
}

fn first_line_width(source: &SourceFile, start: usize, end: usize) -> usize {
    source
        .as_bytes()
        .get(start..end)
        .and_then(|bytes| bytes.split(|&b| b == b'\n').next())
        .map(|bytes| String::from_utf8_lossy(bytes).chars().count())
        .unwrap_or(1)
}

fn is_block_loop<'a>(source: &SourceFile, node: Node<'a>, config: &CopConfig) -> Option<Node<'a>> {
    let call = node.parent()?;
    if !is_loop_method(source, call) {
        return None;
    }
    if matches_allowed_pattern(source, call, config) {
        return None;
    }
    Some(call)
}

impl Cop for UnreachableLoop {
    fn name(&self) -> &'static str {
        "Lint/UnreachableLoop"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &[
            "block",
            "do_block",
            "while",
            "until",
            "while_modifier",
            "until_modifier",
            "for",
        ]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let statements = loop_statements(node);
        if statements.is_empty() {
            return;
        }
        if !is_single_iteration_loop(source, node, config) {
            return;
        }
        let Some(stmt) = statements
            .iter()
            .copied()
            .find(|s| break_statement(source, *s))
        else {
            return;
        };
        report_exit(self, source, node, &statements, stmt, diagnostics);
    }
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnreachableLoop, "cops/lint/unreachable_loop");
}
